import Quickshell
import QtQuick
import "../../../core"
import ".."

// The window's own minimize, maximize (restore) and close (179 WC1), for
// the end of an app's header: a hairline, then three Look.control.sm
// buttons; close's state layer turns error on hover. Shown only while the
// window draws no desktop title bar and wants ours (AppWindow's
// `ownControls`, from `decorations`); on Hyprland it takes no space.
//   window:    the AppWindow (default: the one it is in; any window with
//              `ownControls`, `maximized`, `minimized`, closeRequested())
Row {
    id: root

    property var window: QsWindow.window
    readonly property bool shown: window?.ownControls ?? false
    readonly property bool maximized: window?.maximized ?? false

    visible: shown
    width: shown ? implicitWidth : 0
    spacing: Look.space.xs

    Rectangle {
        anchors.verticalCenter: parent.verticalCenter
        width: Look.stroke.hairline
        height: Look.icon.md
        color: Theme.outlineVariant
    }
    Item {
        width: Look.space.xs
        height: 1
    }
    IconButton {
        anchors.verticalCenter: parent.verticalCenter
        size: "sm"
        kind: "plain"
        icon: "remove"
        accessibleName: "Minimize"
        onClicked: root.window.minimized = true
    }
    IconButton {
        anchors.verticalCenter: parent.verticalCenter
        size: "sm"
        kind: "plain"
        icon: root.maximized ? "filter_none" : "crop_square"
        accessibleName: root.maximized ? "Restore" : "Maximize"
        onClicked: root.window.maximized = !root.maximized
    }
    IconButton {
        id: close
        anchors.verticalCenter: parent.verticalCenter
        size: "sm"
        kind: "plain"
        icon: "close"
        accessibleName: "Close"
        fill: hovered ? Theme.error : "transparent"
        contentColor: hovered ? Theme.onError : Theme.onSurfaceVariant
        onClicked: root.window.closeRequested()
    }
}
