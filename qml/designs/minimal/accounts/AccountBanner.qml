import QtQuick
import "../../../core"
import "../blocks"
import ".."

// An account's problem and its fix: an error
// container with the words and a button (Sign in, Try again); quiet for
// offline.
//   text, offline, fixText, fixIcon; fix()
Rectangle {
    id: root

    property string text: ""
    property bool offline: false
    property string fixText: ""
    property string fixIcon: "refresh"
    signal fix

    height: Math.max(Look.control.lg, bannerText.implicitHeight + 2 * Look.space.md)
    radius: Look.radiusSmall
    color: root.offline ? Theme.surfaceContainerHighest : Theme.errorContainer

    Icon {
        id: bannerIcon
        x: Look.space.md
        anchors.verticalCenter: parent.verticalCenter
        name: root.offline ? "cloud_off" : "error"
        size: Look.icon.lg
        color: root.offline ? Theme.onSurfaceVariant : Theme.onErrorContainer
    }
    Label {
        id: bannerText
        anchors.left: bannerIcon.right
        anchors.leftMargin: Look.space.md
        anchors.right: fixButton.left
        anchors.rightMargin: Look.space.md
        anchors.verticalCenter: parent.verticalCenter
        role: "body"
        wrapMode: Text.Wrap
        color: root.offline ? Theme.onSurface : Theme.onErrorContainer
        text: root.text
    }
    Button {
        id: fixButton
        visible: root.fixText !== ""
        anchors.right: parent.right
        anchors.rightMargin: Look.space.sm
        anchors.verticalCenter: parent.verticalCenter
        size: "sm"
        icon: root.fixIcon
        text: root.fixText
        onClicked: root.fix()
    }
}
