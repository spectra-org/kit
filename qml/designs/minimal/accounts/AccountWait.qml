import QtQuick
import "../../../core"
import "../blocks"
import ".."

// A sign-in waiting on the user elsewhere: the
// browser, a code to type there, an approval; an hourglass and the words.
//   text
Rectangle {
    id: root

    property string text: ""

    height: waitText.implicitHeight + 2 * Look.space.md
    radius: Look.radiusSmall
    color: Theme.surfaceContainerHigh

    Icon {
        id: waitIcon
        x: Look.space.md
        anchors.verticalCenter: parent.verticalCenter
        name: "hourglass_top"
        size: Look.icon.lg
        color: Theme.yellow
    }
    Label {
        id: waitText
        anchors.left: waitIcon.right
        anchors.leftMargin: Look.space.md
        anchors.right: parent.right
        anchors.rightMargin: Look.space.md
        anchors.verticalCenter: parent.verticalCenter
        role: "body"
        wrapMode: Text.Wrap
        text: root.text
    }
}
