import Quickshell
import QtQuick
import "qml/designs/minimal"

// tools/window-test: see run.sh. An AppWindow without Hyprland: opens as
// its memory says, remembers maximized and its normal size on close.
ShellRoot {
    id: root

    property int step: 0

    AppWindow {
        id: win
        title: "window-test"
        memory: Quickshell.env("PROBE_MEMORY")
        preferred: Qt.size(640, 480)
        minimum: Qt.size(300, 200)
    }

    Timer {
        interval: 600
        repeat: true
        running: true
        onTriggered: {
            const s = root.step++;
            if (s === 0) {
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
