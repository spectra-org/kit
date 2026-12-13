import Quickshell
import QtQuick
import "qml/designs/minimal"
import "qml/designs/minimal/blocks"

// tools/window-test: see run.sh. An AppWindow without Hyprland: opens as
// its memory says, remembers maximized and its normal size on close; its
// decorations (PROBE_DECORATIONS) as the frame flag and the header's
// WindowControls.
ShellRoot {
    id: root

    property int step: 0

    AppWindow {
        id: win
        title: "window-test"
        memory: Quickshell.env("PROBE_MEMORY")
        decorations: Quickshell.env("PROBE_DECORATIONS") || "auto"
        preferred: Qt.size(640, 480)
        minimum: Qt.size(300, 200)

        WindowControls {
            id: controls
            anchors.right: parent.right
        }
    }

    Timer {
        interval: 600
        repeat: true
        running: true
        onTriggered: {
            const s = root.step++;
            if (s === 0) {
                const w = controls.Window.window;
                const frameless = w ? (w.flags & Qt.FramelessWindowHint) !== 0 : "none";
                console.log("PROBE chrome=" + win.chrome + " frameless=" + frameless + " controls=" + controls.visible + " width=" + controls.width);
                console.log("PROBE open maximized=" + win.maximized + " fixed=" + win.fixed + " max=" + win.maximumSize.width + " size=" + Math.round(win.openSize.width) + "x" + Math.round(win.openSize.height) + " placed=" + win.hypr.donePlacing);
                win.maximized = !win.maximized;
            } else if (s === 1) {
                console.log("PROBE toggled maximized=" + win.maximized);
                win.open = false;
            } else {
                console.log("PROBE closed");
                Qt.quit();
            }
        }
    }
}
