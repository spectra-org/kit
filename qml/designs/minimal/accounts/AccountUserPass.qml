import Quickshell
import QtQuick
import "../../../core"
import "../blocks"
import ".."

// A user and a password in an add form: side by side (each half wide), or,
// while "Fill from vault" shows (173 VS1), the user full width with the
// button beside it at the field's height and the password under it (half
// a form left the field a stub beside the button). Set the width.
//   user, password: what is typed; userShown: the user field shows
//   userLabel, passLabel, passHint; userPlaceholder, passPlaceholder
//   fillClass: the form window's class (default this process's AppId, as
//   the window manager knows it; "" : no fill button); fillUrl: the
//   server the vault searches for; fillApp: the app's name on the vault's
//   sheet; fillForce: show it without a vault. A press focuses the user
//   field (the vault types user, Tab, password there).
//   (read) fillButton: the button (AccountVaultFill); stacked
Grid {
    id: root

    readonly property alias user: userField.text
    readonly property alias password: passField.text
    property bool userShown: true
    property string userLabel: "User"
    property string passLabel: "Password"
    property string passHint: "Goes to the keyring, never to a file."
    property string userPlaceholder: ""
    property string passPlaceholder: ""
    property string fillClass: Quickshell.appId
    property string fillUrl: ""
    property string fillApp: ""
    property bool fillForce: false
    readonly property alias fillButton: vaultButton
    readonly property bool stacked: userShown && vaultButton.shown
    readonly property real _cell: stacked ? width : (width - columnSpacing) / 2

    columns: stacked ? 1 : 2
    columnSpacing: Look.space.md
    rowSpacing: Look.space.lg

    AccountFormField {
        visible: root.userShown
        width: root._cell
        label: root.userLabel
        hint: vaultButton.error
        Row {
            width: parent.width
            spacing: Look.space.sm

            Field {
                id: userField
                objectName: "user"
                width: parent.width - (vaultButton.shown ? vaultButton.width + parent.spacing : 0)
                fill: Theme.surfaceContainerHighest
                placeholder: root.userPlaceholder
            }
            AccountVaultFill {
                id: vaultButton
                objectName: "fill"
                height: userField.height
                anchors.verticalCenter: userField.verticalCenter
                cls: root.fillClass
                url: root.fillUrl
                app: root.fillApp
                onAsked: userField.forceActiveFocus()
                force: root.fillForce
            }
        }
    }
    AccountFormField {
        width: root._cell
        label: root.passLabel
        hint: root.passHint
        Field {
            id: passField
            objectName: "password"
            width: parent.width
            fill: Theme.surfaceContainerHighest
            password: true
            placeholder: root.passPlaceholder
        }
    }
}
