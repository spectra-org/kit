import QtQuick
import "../../../core"
import "../blocks"
import ".."

// One account in an accounts list (106, from music 100 MR3): avatar with
// its status dot, the name, one state line (a thin progress bar under it
// while a phase with a total syncs; its tone: error, primary, warn, ok
// (green, the vault's "unlocked", 105) or quiet). The selected one tinted.
//   account:  a state.<app>.accounts[] entry
//   provider: the app's accounts module (stateOf, kindIcon, kindTertiary)
//   selected: shown in the detail pane
//   clicked()
ListRow {
    id: root

    property var account: null
    property var provider: null

    readonly property var line: provider?.stateOf(account) ?? {
        text: "",
        tone: ""
    }
    readonly property var sync: account?.sync ?? {}

    height: Look.control.lg + Look.space.md
    Accessible.name: (account?.name ?? "") + ", " + line.text

    AccountAvatar {
        id: avatar
        x: Look.space.sm
        anchors.verticalCenter: parent.verticalCenter
        account: root.account
        icon: root.provider?.kindIcon(root.account?.kind ?? "") ?? "account_circle"
        tertiary: root.provider?.kindTertiary(root.account?.kind ?? "") ?? false
    }
    Column {
        anchors.left: avatar.right
        anchors.leftMargin: Look.space.md
        anchors.right: parent.right
        anchors.rightMargin: Look.space.sm
        anchors.verticalCenter: parent.verticalCenter
        spacing: Look.space.xs / 2

        Label {
            width: parent.width
            role: "bodyStrong"
            color: root.account?.enabled === false ? root.fgVariant : root.fg
            elide: Text.ElideRight
            text: root.account?.name ?? ""
        }
        Label {
            width: parent.width
            role: "caption"
            elide: Text.ElideRight
            color: root.line.tone === "error" ? Theme.error : root.line.tone === "primary" ? Theme.primary : root.line.tone === "warn" ? Theme.yellow : root.line.tone === "ok" ? Theme.green : root.fgVariant
            text: root.line.text
        }
        Rectangle {
            visible: root.sync.status === "syncing" && (root.sync.total ?? 0) > 0
            width: parent.width
            height: Look.space.xs
            radius: height / 2
            color: Theme.surfaceContainerHighest

            Rectangle {
                width: parent.width * Math.min(1, (root.sync.done ?? 0) / Math.max(1, root.sync.total ?? 1))
                height: parent.height
                radius: height / 2
                color: Theme.primary
            }
        }
    }
}
