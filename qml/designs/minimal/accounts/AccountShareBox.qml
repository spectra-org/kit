import QtQuick
import "../../../core"
import "../blocks"
import ".."

// The box on an app's sign-in when no shared account exists yet (174
// NA1/NA2): "Let my other apps use this account". On (the default), the
// sign-in also becomes the shared account; off, it stays the app's own.
// The app works the same either way. Set the width.
//   checked; apps: who else would use it ("Files, sync"; "" : none named)
Item {
    id: root

    property bool checked: true
    property string apps: ""

    implicitHeight: Math.max(box.height, line.implicitHeight)
    activeFocusOnTab: true
    Accessible.role: Accessible.CheckBox
    Accessible.name: line.text
    Accessible.checkable: true
    Accessible.checked: checked
    Accessible.onToggleAction: root.checked = !root.checked
    Accessible.onPressAction: root.checked = !root.checked
    Keys.onSpacePressed: checked = !checked

    Rectangle {
        id: box
        anchors.verticalCenter: parent.verticalCenter
        width: Look.icon.md
        height: width
        radius: Look.space.xs
        color: root.checked ? Theme.primary : "transparent"
        border.width: root.checked ? 0 : Look.stroke.ring
        border.color: root.activeFocus ? Theme.primary : Theme.outline

        Icon {
            anchors.centerIn: parent
            visible: root.checked
            name: "check"
            size: Look.icon.sm
            color: Theme.onPrimary
        }
    }
    Label {
        id: line
        anchors.left: box.right
        anchors.leftMargin: Look.space.sm
        anchors.right: parent.right
        anchors.verticalCenter: parent.verticalCenter
        role: "body"
        wrapMode: Text.Wrap
        text: "Let my other apps use this account" + (root.apps !== "" ? " (" + root.apps + ")" : "")
    }
    MouseArea {
        anchors.fill: parent
        cursorShape: Qt.PointingHandCursor
        onClicked: root.checked = !root.checked
    }
}
