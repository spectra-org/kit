import Quickshell
import QtQuick
import "qml/core"

// tools/desktop-colours-test: see run.sh. Prints the roles Theme settled on.
ShellRoot {
    // Touches Theme at start, so its files load before the print.
    readonly property color touch: Theme.surface

    Timer {
        interval: 1500
        running: true
        onTriggered: {
            const roles = ["surface", "surfaceContainer", "surfaceContainerHigh", "surfaceContainerHighest", "onSurface", "onSurfaceVariant", "outline", "primary", "onPrimary", "primaryContainer", "error", "errorContainer", "tertiary", "yellow", "green"];
            console.log("PROBE scheme=" + Theme.scheme + " mode=" + Theme.mode + " " + roles.map(r => r + "=" + Theme[r]).join(" "));
            Qt.quit();
        }
    }
}
