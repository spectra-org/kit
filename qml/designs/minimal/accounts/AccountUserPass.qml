import QtQuick
import "../../../core"
import "../blocks"
import ".."

// A user and a password side by side in an add form (each half wide), with
// "Fill from vault" beside the user while the vault answers (173 VS1).
// Set the width.
//   user, password: what is typed; userShown: the user field shows
//   userLabel, passLabel, passHint; userPlaceholder, passPlaceholder
//   fillClass: the form window's class ("" : no fill button); fillUrl: the
//   server the vault searches for; fillApp: the app's name on the vault's
//   sheet; fillForce: show it without a vault. A press focuses the user
//   field (the vault types user, Tab, password there).
Row {
    id: root

    readonly property alias user: userField.text
    readonly property alias password: passField.text
    property bool userShown: true
    property string userLabel: "User"
    property string passLabel: "Password"
    property string passHint: "Goes to the keyring, never to a file."
    property string userPlaceholder: ""
    property string passPlaceholder: ""
    property string fillClass: ""
    property string fillUrl: ""
    property string fillApp: ""
    property bool fillForce: false

    spacing: Look.space.md

    AccountFormField {
        visible: root.userShown
        width: (parent.width - Look.space.md) / 2
        label: root.userLabel
        hint: vaultButton.error
        Row {
            width: parent.width
            spacing: Look.space.sm

            Field {
                id: userField
                width: parent.width - (vaultButton.shown ? vaultButton.width + parent.spacing : 0)
                fill: Theme.surfaceContainerHighest
                placeholder: root.userPlaceholder
            }
            AccountVaultFill {
                id: vaultButton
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
        width: (parent.width - Look.space.md) / 2
        label: root.passLabel
        hint: root.passHint
        Field {
            id: passField
            width: parent.width
            fill: Theme.surfaceContainerHighest
            password: true
            placeholder: root.passPlaceholder
        }
    }
}
