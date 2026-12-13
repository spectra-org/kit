import Quickshell
import Quickshell.Io
import QtQuick

// Where an app window was left, per monitor, in a small JSON
// file: `{"version":1,"last":"DP-1","monitors":{"DP-1":{"floating":true,
// "x":40,"y":60,"w":1200,"h":800}}}` (x, y relative to the monitor,
// Hyprland's logical px). Without Hyprland (KDE, GNOME: the app can neither
// see nor set its position) only `"desktop":{"maximized":true,"w":1200,
// "h":800}` is kept: maximized, and its size when it was not.
// Read on first use (blocking: a few bytes), written 300 ms after a change.
// Data only.
//   path:  the file ("" = remember nothing)
//   flush(): write a pending change now
//   remember(g): g = {monitor, floating, x, y, w, h} (AppToplevel.geometry)
//   recall(monitor): that monitor's entry, else the last one's way
//                    (floating with its size, no position; or tiled),
//                    else null (never left anywhere)
//   rememberDesktop(d): d = {maximized, w, h}; w, h count only while not
//                    maximized
//   recallDesktop(): {maximized, w, h} (w, h 0 when unknown), else null
Scope {
    id: root

    property string path: ""
    property var monitors: ({})
    property string last: ""
    property var desktop: null

    function rememberDesktop(d: var): void {
        if (path === "" || !d)
            return;
        load();
        const old = desktop ?? {
            maximized: false,
            w: 0,
            h: 0
        };
        const keep = d.maximized === true || !(d.w > 0 && d.h > 0);
        const e = {
            maximized: d.maximized === true,
            w: keep ? old.w : d.w | 0,
            h: keep ? old.h : d.h | 0
        };
        if (desktop !== null && JSON.stringify(old) === JSON.stringify(e))
            return;
        desktop = e;
        save.restart();
    }
    function recallDesktop(): var {
        load();
        return desktop === null ? null : Object.assign({}, desktop);
    }

    function remember(g: var): void {
        if (path === "" || !g || !g.monitor)
            return;
        load();
        const e = {
            floating: g.floating === true,
            x: g.x | 0,
            y: g.y | 0,
            w: g.w | 0,
            h: g.h | 0
        };
        const old = monitors[g.monitor];
        if (last === g.monitor && old && JSON.stringify(old) === JSON.stringify(e))
            return;
        const m = Object.assign({}, monitors);
        m[g.monitor] = e;
        monitors = m;
        last = g.monitor;
        save.restart();
    }

    // Writes a pending change now (before the process ends).
    function flush(): void {
        if (save.running) {
            save.stop();
            write();
        }
    }
    function write(): void {
        if (path === "")
            return;
        const j = {
            version: 1,
            last: last,
            monitors: monitors
        };
        if (desktop !== null)
            j.desktop = desktop;
        file.setText(JSON.stringify(j, null, 2) + "\n");
    }

    // monitor "" (not known yet): the last one's entry.
    function recall(monitor: string): var {
        load();
        const e = monitors[monitor !== "" ? monitor : last];
        if (e)
            return Object.assign({
                monitor: monitor !== "" ? monitor : last,
                here: true
            }, e);
        const l = monitors[last];
        if (l)
            return {
                monitor: monitor,
                here: false,
                floating: l.floating,
                w: l.w,
                h: l.h
            };
        return null;
    }

    FileView {
        id: file
        path: root.path
        blockLoading: true
        printErrors: false
        atomicWrites: true
        // A few bytes, and flush() must land before Qt.quit().
        blockWrites: true
    }

    // Read on first use (blocking: the window decides how to map from it).
    property bool loaded: false
    function load(): void {
        if (loaded || path === "")
            return;
        loaded = true;
        const t = (file.text() ?? "").trim();
        if (t === "")
            return;
        try {
            const j = JSON.parse(t);
            const m = {};
            for (const [k, v] of Object.entries(j?.monitors ?? {})) {
                if (v && typeof v === "object" && v.w > 0 && v.h > 0)
                    m[k] = {
                        floating: v.floating === true,
                        x: v.x | 0,
                        y: v.y | 0,
                        w: v.w | 0,
                        h: v.h | 0
                    };
            }
            monitors = m;
            last = typeof j?.last === "string" && m[j.last] ? j.last : "";
            const d = j?.desktop;
            const sized = d?.w > 0 && d?.h > 0;
            if (d && typeof d === "object")
                desktop = {
                    maximized: d.maximized === true,
                    w: sized ? d.w | 0 : 0,
                    h: sized ? d.h | 0 : 0
                };
        } catch (e) {
            console.warn("windows: " + path + " is not valid JSON; starting over");
        }
    }
    Timer {
        id: save
        interval: 300
        onTriggered: root.write()
    }
}
