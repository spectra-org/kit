import QtQuick
import "../../../core"
import "../blocks"
import ".."

// A setting with a switch: the text, a quiet hint after it, a dot
// when the app changed it, the switch at the end.
//   text, hint, checked, changed; toggled()
Item {
    id: root

    property string text: ""
    property string hint: ""
    property bool checked: false
    property bool changed: false
    signal toggled

    height: Look.control.md

    Row {
        anchors.left: parent.left
        anchors.right: sw.left
        anchors.rightMargin: Look.space.md
        anchors.verticalCenter: parent.verticalCenter
        spacing: Look.space.sm

        Label {
            anchors.verticalCenter: parent.verticalCenter
            role: "body"
            text: root.text
        }
        Rectangle {
            visible: root.changed
            anchors.verticalCenter: parent.verticalCenter
            width: Look.space.sm
            height: width
            radius: width / 2
            color: Theme.yellow
        }
        Label {
            anchors.verticalCenter: parent.verticalCenter
            role: "bodySmall"
            color: Theme.outline
            elide: Text.ElideRight
            text: root.hint
        }
    }
    Switch {
        id: sw
        anchors.right: parent.right
        anchors.verticalCenter: parent.verticalCenter
        checked: root.checked
        accessibleName: root.text
        onToggled: root.toggled()
    }
}
