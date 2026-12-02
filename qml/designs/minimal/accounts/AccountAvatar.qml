import QtQuick
import "../../../core"
import "../blocks"
import ".."

// An account's avatar: its kind's glyph on a tinted
// rounded square (primaryContainer, or tertiaryContainer for an app's
// second kind) with a status dot in the corner: green ok, primary syncing,
// error, outline offline, yellow paused or "Sign in needed"; none while off
// (the avatar dimmed).
//   account:  an accounts entry (state.<app>.accounts[]: enabled, status,
//             login, sync.status, auto_sync)
//   icon:     the kind's glyph
//   tertiary: the tertiary tint
//   size:     the square's side
//   dot:      show the status dot (default true)
Item {
    id: root

    property var account: null
    property string icon: "account_circle"
    property bool tertiary: false
    property int size: Look.control.md
    property bool dot: true

    readonly property string tone: {
        const a = account;
        if (!a || a.enabled === false)
            return "";
        const s = a.sync?.status ?? "";
        if (s === "syncing" || s === "waiting" || a.status === "connecting")
            return "sync";
        if (a.status === "error" || s === "error")
            return "error";
        if (a.status === "keyring")
            return "paused";
        if (a.login === "needed")
            return "paused";
        if (a.status === "offline")
            return "offline";
        if (a.auto_sync === false)
            return "paused";
        return "ok";
    }

    width: size
    height: size

    Rectangle {
        anchors.fill: parent
        radius: Look.radiusSmall
        color: root.account?.enabled === false ? Theme.surfaceContainerHigh : root.tertiary ? Theme.tertiaryContainer : Theme.primaryContainer

        Icon {
            anchors.centerIn: parent
            name: root.icon
            size: root.size >= Look.control.lg ? Look.icon.xl : Look.icon.lg
            filled: true
            color: root.account?.enabled === false ? Theme.outline : Theme.onPrimaryContainer
        }
    }
    Rectangle {
        visible: root.dot && root.tone !== ""
        anchors.right: parent.right
        anchors.bottom: parent.bottom
        anchors.margins: -Look.space.xs / 2
        width: Look.space.md
        height: width
        radius: width / 2
        border.width: Look.stroke.ring + 1
        border.color: Look.surfaceColor("high")
        color: ({
                ok: Theme.green,
                sync: Theme.primary,
                error: Theme.error,
                offline: Theme.outline,
                paused: Theme.yellow
            })[root.tone] ?? Theme.outline
    }
}
