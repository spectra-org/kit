import QtQuick
import "../../../core"
import "../blocks"
import ".."

// An account's sync: one line (the phase while
// syncing, else when it last synced), a progress bar while syncing, and
// Sync now or Stop.
//   syncing, text, done, total (0: not known), showButton; syncNow(), stop()
Item {
    id: root

    property bool syncing: false
    property string text: ""
    property real done: 0
    property real total: 0
    property bool showButton: true
    signal syncNow
    signal stop

    height: Look.control.md

    Column {
        anchors.left: parent.left
        anchors.right: syncButton.left
        anchors.rightMargin: Look.space.md
        anchors.verticalCenter: parent.verticalCenter
        spacing: Look.space.xs

        Label {
            width: parent.width
            role: "bodyStrong"
            elide: Text.ElideRight
            color: root.syncing ? Theme.primary : Theme.onSurface
            text: root.text
        }
        Rectangle {
            visible: root.syncing
            width: parent.width
            height: Look.space.xs
            radius: height / 2
            color: Theme.surfaceContainerHighest

            Rectangle {
                width: root.total > 0 ? parent.width * Math.min(1, root.done / root.total) : parent.width * 0.15
                height: parent.height
                radius: height / 2
                color: Theme.primary
            }
        }
    }
    Button {
        id: syncButton
        anchors.right: parent.right
        anchors.verticalCenter: parent.verticalCenter
        visible: root.showButton
        kind: "tonal"
        size: "sm"
        icon: root.syncing ? "stop_circle" : "sync"
        text: root.syncing ? "Stop" : "Sync now"
        onClicked: root.syncing ? root.stop() : root.syncNow()
    }
}
