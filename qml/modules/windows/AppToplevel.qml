import Quickshell
import Quickshell.Hyprland
import QtQuick

// A shell app window's own Hyprland toplevel, and the few things the
// shell does to it. Data only. The window is found among Hyprland's
// toplevels by this process's pid (Quickshell.processId) and its title, so
// nothing here ever acts on another app's window; every dispatch names its
// address. While it is not found yet the toplevel list is refreshed
// (lastIpcObject carries pid and floating) every 100 ms for up to 5 s.
//
// mode "float": once found, if Hyprland tiled it (AppWindow already asks
// for a float by mapping it fixed-size, which Hyprland floats and centres),
// it is floated, resized to `floatSize` and centred; with `moveTo` it is
// then moved there (where it was left). "tile": nothing on
// map, unless `forceTiled` (it was left tiled): if Hyprland floated it
// anyway, it is tiled again. "rules": nothing, ever.
//
// `track`: while shown, `geometry` follows where the window
// is ({monitor, floating, x, y, w, h}; x, y relative to its monitor, all
// in Hyprland's logical layout px): the list is refreshed every second and
// at once on a float change of this window (Hyprland reports no resize or
// pixel move). It keeps the last value after the window is gone.
//   active:  the window is shown (search while true)
//   title:   its exact title
//   mode:    float | tile | rules
//   floatSize: the float size (logical px)
//   moveTo:  null | {monitor, x, y}: where a float goes (only when it
//            opened on that monitor; kept on screen)
//   forceTiled: tile it again if it opened floating (mode tile)
//   track, geometry
//   toplevel, found, focused, onCurrent
//   placed(): found the first time (after the float request)
//   raise(): onto the current workspace (centred again in mode float when
//            the monitor changed) and focused; without Hyprland: remap()
//
// Without Hyprland (no HYPRLAND_INSTANCE_SIGNATURE: KDE, GNOME) nothing is
// searched or dispatched: placed at once, the desktop places the window;
// `focused` is the window's own `windowActive`; raise() asks the window
// to map again (remap), which the desktop puts on the current desktop and
// output and focuses.
//   hyprland, windowActive (set by the window), remap()
QtObject {
    id: root

    property bool active: false
    property string title: ""
    property string mode: "float"
    property size floatSize: Qt.size(0, 0)
    property var moveTo: null
    property bool forceTiled: false
    property bool track: false
    property var geometry: null

    signal placed
    signal remap

    readonly property bool hyprland: (Quickshell.env("HYPRLAND_INSTANCE_SIGNATURE") ?? "") !== ""
    property bool windowActive: false

    readonly property var toplevel: {
        if (!active || title === "" || !hyprland)
            return null;
        const pid = Quickshell.processId;
        return Hyprland.toplevels.values.find(t => t.title === title && t.lastIpcObject?.pid === pid) ?? null;
    }
    readonly property bool found: toplevel !== null
    readonly property bool onCurrent: found && toplevel.workspace !== null && toplevel.workspace === Hyprland.focusedWorkspace
    // Quickshell keeps `activated` after a switch to an empty workspace:
    // focused only on the current one.
    readonly property bool focused: hyprland ? onCurrent && toplevel?.activated === true : active && windowActive
    readonly property string selector: found ? "address:0x" + toplevel.address : ""

    // The fixed float size is freed once placed (mode float).
    property bool donePlacing: false
    property bool handled: false
    onFoundChanged: {
        if (!found || handled)
            return;
        handled = true;
        const floating = toplevel.lastIpcObject?.floating === true;
        if (mode === "float") {
            if (!floating)
                floatIt();
            // Hyprland centres a new float after the map, which undoes a
            // move sent at once: moved a moment later (checked 0.57.1).
            if (moveTo !== null) {
                moveLater.start();
                return;
            }
        } else if (mode === "tile" && forceTiled && floating)
            tileIt();
        placedNow();
    }
    function placedNow(): void {
        donePlacing = true;
        placed();
        if (hyprland)
            settle.restart();
    }
    property Timer moveLater: Timer {
        interval: 120
        onTriggered: {
            root.moveIt();
            root.placedNow();
        }
    }
    // Reset while hidden, so the next show maps with the float request
    // already in place (AppWindow's fixed size).
    onActiveChanged: {
        tries = 0;
        tracking = false;
        moveLater.stop();
        if (active && hyprland)
            search.start();
        else if (active)
            placedNow();
        else {
            donePlacing = false;
            handled = false;
        }
    }
    // A new window of ours: look at once rather than at the next poll.
    property Connections opened: Connections {
        target: root.hyprland && root.active && !root.found ? Hyprland : null
        function onRawEvent(e) {
            if (e.name === "openwindow")
                Hyprland.refreshToplevels();
        }
    }

    property int tries: 0
    property Timer search: Timer {
        interval: 100
        repeat: true
        running: false
        onTriggered: {
            if (root.found || !root.active || ++root.tries > 50) {
                // Not found (not Hyprland?): stop asking, free the size.
                if (!root.found && root.active)
                    root.donePlacing = true;
                stop();
                return;
            }
            Hyprland.refreshToplevels();
        }
    }
    Component.onCompleted: {
        if (active && hyprland)
            search.start();
        else if (active)
            placedNow();
    }

    // --- Where it is (track) -------------------------------------------------

    // Our own dispatches settle first; then the geometry counts.
    property bool tracking: false
    property Timer settle: Timer {
        interval: 600
        onTriggered: {
            root.tracking = root.track && root.mode !== "rules";
            Hyprland.refreshToplevels();
        }
    }
    property Timer poll: Timer {
        interval: 1000
        repeat: true
        running: root.tracking && root.found
        onTriggered: Hyprland.refreshToplevels()
    }
    property Connections ipcObject: Connections {
        target: root.tracking ? root.toplevel : null
        function onLastIpcObjectChanged() {
            root.readGeometry();
        }
        function onMonitorChanged() {
            root.readGeometry();
        }
    }
    property Connections events: Connections {
        target: root.tracking ? Hyprland : null
        function onRawEvent(e) {
            if (root.found && e.name === "changefloatingmode" && e.data.startsWith(root.toplevel.address + ","))
                Hyprland.refreshToplevels();
        }
    }
    onTrackingChanged: {
        if (tracking)
            readGeometry();
    }
    function readGeometry(): void {
        if (!tracking || !found)
            return;
        const o = toplevel.lastIpcObject;
        const m = toplevel.monitor;
        if (!o || !m || !o.at || !o.size)
            return;
        const g = {
            monitor: m.name,
            floating: o.floating === true,
            x: Math.round(o.at[0] - m.x),
            y: Math.round(o.at[1] - m.y),
            w: Math.round(o.size[0]),
            h: Math.round(o.size[1])
        };
        if (g.w > 0 && g.h > 0 && JSON.stringify(g) !== JSON.stringify(geometry))
            geometry = g;
    }

    // --- Dispatches (our window's address only) ------------------------------

    // For a double-quoted Lua string.
    function lua(s) {
        return String(s).replace(/\\/g, "\\\\").replace(/"/g, "\\\"");
    }

    function floatIt(): void {
        if (!found)
            return;
        const w = Math.round(floatSize.width), h = Math.round(floatSize.height);
        if (Hyprland.usingLua) {
            const win = `window = "${lua(selector)}"`;
            Hyprland.dispatch(`hl.dsp.window.float({ action = "enable", ${win} })`);
            if (w > 0 && h > 0)
                Hyprland.dispatch(`hl.dsp.window.resize({ x = ${w}, y = ${h}, ${win} })`);
            Hyprland.dispatch(`hl.dsp.window.center({ ${win} })`);
        } else {
            Hyprland.dispatch(`setfloating ${selector}`);
            if (w > 0 && h > 0)
                Hyprland.dispatch(`resizewindowpixel exact ${w} ${h},${selector}`);
            // centerwindow acts on the focused window only: ours, once focused.
            Hyprland.dispatch(`focuswindow ${selector}`);
            Hyprland.dispatch(`centerwindow`);
        }
    }

    // To moveTo, when it opened on that monitor, kept on its screen.
    function moveIt(): void {
        const m = toplevel?.monitor;
        if (!found || !m || moveTo === null || m.name !== moveTo.monitor)
            return;
        const s = m.scale > 0 ? m.scale : 1;
        const sw = m.width / s, sh = m.height / s;
        const clamp = (v, hi) => Math.max(0, Math.min(v, Math.max(0, hi)));
        const x = Math.round(m.x + clamp(moveTo.x, sw - floatSize.width));
        const y = Math.round(m.y + clamp(moveTo.y, sh - floatSize.height));
        if (Hyprland.usingLua)
            Hyprland.dispatch(`hl.dsp.window.move({ x = ${x}, y = ${y}, window = "${lua(selector)}" })`);
        else
            Hyprland.dispatch(`movewindowpixel exact ${x} ${y},${selector}`);
    }

    function tileIt(): void {
        if (!found)
            return;
        if (Hyprland.usingLua)
            Hyprland.dispatch(`hl.dsp.window.float({ action = "disable", window = "${lua(selector)}" })`);
        else
            Hyprland.dispatch(`settiled ${selector}`);
    }

    function raise(): void {
        if (!hyprland) {
            remap();
            return;
        }
        if (!found)
            return;
        const ws = Hyprland.focusedWorkspace;
        const moved = ws !== null && ws.id > 0 && toplevel.workspace !== ws;
        const otherMonitor = moved && toplevel.monitor !== ws.monitor;
        if (Hyprland.usingLua) {
            const win = `window = "${lua(selector)}"`;
            if (moved)
                Hyprland.dispatch(`hl.dsp.window.move({ workspace = "${ws.id}", follow = false, ${win} })`);
            Hyprland.dispatch(`hl.dsp.focus({ ${win} })`);
            if (otherMonitor && mode === "float")
                Hyprland.dispatch(`hl.dsp.window.center({ ${win} })`);
        } else {
            if (moved)
                Hyprland.dispatch(`movetoworkspacesilent ${ws.id},${selector}`);
            Hyprland.dispatch(`focuswindow ${selector}`);
            if (otherMonitor && mode === "float")
                Hyprland.dispatch(`centerwindow`);
        }
    }
}
