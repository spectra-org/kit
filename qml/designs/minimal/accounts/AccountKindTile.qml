import QtQuick
import "../../../core"
import "../blocks"
import ".."

// A kind of account to add: its avatar,
// name and what it serves; the picked one ringed in primary.
//   kind, icon, tertiary (the avatar), title, body, selected; clicked()
ListRow {
    id: root

    property string kind: ""
    property string icon: "account_circle"
    property bool tertiary: false
    property string title: ""
    property string body: ""

    height: Look.control.lg * 2
    radius: Look.radiusNormal
    tabStop: true
    Accessible.name: title

    Rectangle {
        anchors.fill: parent
        radius: root.radius
        color: "transparent"
        border.width: Look.stroke.ring
        border.color: root.selected ? Theme.primary : Theme.outlineVariant
    }
    AccountAvatar {
        id: avatar
        x: Look.space.md
        anchors.verticalCenter: parent.verticalCenter
        account: ({
                kind: root.kind,
                enabled: true,
                status: ""
            })
        icon: root.icon
        tertiary: root.tertiary
        dot: false
        size: Look.control.lg
    }
    Column {
        anchors.left: avatar.right
        anchors.leftMargin: Look.space.md
        anchors.right: parent.right
        anchors.rightMargin: Look.space.md
        anchors.verticalCenter: parent.verticalCenter
        spacing: Look.space.xs / 2

        Label {
            role: "bodyStrong"
            color: root.fg
            text: root.title
        }
        Label {
            width: parent.width
            role: "bodySmall"
            color: root.fgVariant
            wrapMode: Text.Wrap
            text: root.body
        }
    }
}
