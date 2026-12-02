import QtQuick
import "../../../core"
import "../blocks"
import ".."

// The top of an account's detail: the avatar,
// the name, a line under it (kind · host), and tools at the end (the
// children: open in browser, copy config, …).
//   account, icon, tertiary (the avatar); subtitle; tools as children
Item {
    id: root

    property var account: null
    property string icon: "account_circle"
    property bool tertiary: false
    property string subtitle: ""
    default property alias tools: toolRow.data

    height: Look.control.lg + Look.space.sm

    AccountAvatar {
        id: avatar
        anchors.verticalCenter: parent.verticalCenter
        account: root.account
        icon: root.icon
        tertiary: root.tertiary
        size: Look.control.lg + Look.space.sm
    }
    Column {
        anchors.left: avatar.right
        anchors.leftMargin: Look.space.lg
        anchors.right: toolRow.left
        anchors.verticalCenter: parent.verticalCenter
        spacing: Look.space.xs / 2

        Label {
            width: parent.width
            role: "headline"
            elide: Text.ElideRight
            text: root.account?.name ?? ""
        }
        Label {
            width: parent.width
            role: "body"
            color: Theme.onSurfaceVariant
            elide: Text.ElideRight
            text: root.subtitle
        }
    }
    Row {
        id: toolRow
        anchors.right: parent.right
        anchors.verticalCenter: parent.verticalCenter
        spacing: Look.space.xs
    }
}
