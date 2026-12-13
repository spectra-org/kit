import Quickshell
import QtQuick

// Where a press moves the window (179 WC1): an app header's empty space,
// put under its controls. A drag hands the move to the desktop
// (startSystemMove), a double click maximizes or restores. Active only
// while the window has no desktop title bar (AppWindow's `frameless`), so
// on Hyprland a press here does nothing.
//   window: the AppWindow (default: the one it is in)
Item {
    id: root

    property var window: QsWindow.window
    readonly property bool active: window?.frameless ?? false

    DragHandler {
        enabled: root.active
        target: null
        onActiveChanged: {
            if (active)
                root.window.startSystemMove();
        }
    }
    TapHandler {
        enabled: root.active
        onDoubleTapped: root.window.maximized = !root.window.maximized
    }
}
