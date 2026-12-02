import Quickshell
import Quickshell.Hyprland
import QtQuick
import "../../modules/windows"

// A panel as a real app window: a Quickshell FloatingWindow, an ordinary xdg
// toplevel that Hyprland manages like any app (no focus grab needed). After
// Caelestia's settings window (modules/controlcenter/WindowFactory.qml, GPL-3.0).
//
// Identified by its process's app id (`//@ pragma AppId`; Quickshell 0.3.2 has
// one app id per process, none per window) and its title; Hyprland rules match
// the class and the title.
//
// Shown while `open`: hiding unmaps the toplevel but keeps the window and its
// content, so showing it again is instant; Hyprland sees a new toplevel each time.
//
// mode: "float" maps it fixed-size at `preferred` (minimum = maximum size:
// Hyprland floats such windows and centres them), then frees the size; if it
// still tiled (a rule), AppToplevel floats, resizes and centres it, by its
// address only. "tile": Hyprland places it. "rules": Spectra adds nothing.
// With `memory` it opens the way it was left on the focused
// monitor (WindowMemory): floating at its size and position (the fixed-size
// map at that size, then moved there), or tiled (no fixed size; tiled again
// if Hyprland floated it); never left anywhere: `mode`. Not with "rules".
//   title:      the window title (also how the shell finds its toplevel)
//   open:       shown
//   mode:       float | tile | rules (the first open ever, with memory)
//   memory:     a file where it was left per monitor ("" = always `mode`)
//   preferred:  the size it opens at (float)
//   minimum:    the smallest size
//   escCloses:  Esc that nothing inside took closes it
//   hypr:       its AppToplevel (found, focused, raise())
//   closeRequested(): Esc, or closed by the compositor while open (the
//               toplevel is gone; set `open` false to keep it hidden)
FloatingWindow {
    id: win

    property bool open: true
    property string mode: "float"
    property string memory: ""
    property size preferred: Qt.size(1280, 800)
    property size minimum: Qt.size(400, 400)
    property bool escCloses: true
    readonly property alias hypr: top
    default property alias content: body.data

    signal closeRequested

    // How this show places it (prepare()): float | tile | rules, and the
    // float size.
    property string placement: mode
    property size openSize: preferred
    // Fixed-size until Hyprland has placed it (float only).
    readonly property bool fixed: placement === "float" && !top.donePlacing

    color: Look.surfaceColor("normal")
    visible: false
    implicitWidth: preferred.width
    implicitHeight: preferred.height
    minimumSize: fixed ? openSize : minimum
    // Qt's "no maximum" (QWINDOWSIZE_MAX); sent to Wayland as unbounded.
    maximumSize: fixed ? openSize : Qt.size(16777215, 16777215)

    function prepare(): void {
        const r = mode === "rules" || memory === "" ? null : mem.recall(Hyprland.focusedMonitor?.name ?? "");
        top.moveTo = null;
        top.forceTiled = false;
        if (r === null) {
            placement = mode;
            openSize = preferred;
        } else if (r.floating) {
            placement = "float";
            openSize = Qt.size(Math.max(r.w, minimum.width), Math.max(r.h, minimum.height));
            if (r.here)
                top.moveTo = {
                    monitor: r.monitor,
                    x: r.x,
                    y: r.y
                };
        } else {
            placement = "tile";
            top.forceTiled = true;
        }
        // The size it maps at (a hidden window keeps the size it had).
        if (placement === "float") {
            const w = Math.round(openSize.width), h = Math.round(openSize.height);
            if (implicitWidth === w)
                implicitWidth = w + 1;
            if (implicitHeight === h)
                implicitHeight = h + 1;
            implicitWidth = w;
            implicitHeight = h;
        }
    }
    function show(): void {
        if (visible)
            return;
        prepare();
        visible = true;
    }
    onOpenChanged: {
        if (open)
            Qt.callLater(() => {
                if (win.open)
                    win.show();
            });
        else {
            mem.remember(top.geometry);
            mem.flush();
            visible = false;
        }
    }
    Component.onCompleted: {
        if (open)
            show();
    }

    onVisibleChanged: {
        if (!visible && open)
            closeRequested();
    }

    WindowMemory {
        id: mem
        path: win.mode === "rules" ? "" : win.memory
    }

    AppToplevel {
        id: top
        active: win.visible
        title: win.title
        mode: win.placement
        floatSize: win.openSize
        track: win.memory !== "" && win.mode !== "rules"
        onGeometryChanged: mem.remember(geometry)
    }

    FocusScope {
        id: body
        anchors.fill: parent
        focus: true
        Keys.onEscapePressed: e => {
            if (win.escCloses)
                win.closeRequested();
            else
                e.accepted = false;
        }
    }
}
