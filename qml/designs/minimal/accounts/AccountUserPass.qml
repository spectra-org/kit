import QtQuick
import "../../../core"
import "../blocks"
import ".."

// A user and a password side by side in an add form (each half wide).
// Set the width.
//   user, password: what is typed; userShown: the user field shows
//   userLabel, passLabel, passHint; userPlaceholder, passPlaceholder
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

    spacing: Look.space.md

    AccountFormField {
        visible: root.userShown
        width: (parent.width - Look.space.md) / 2
        label: root.userLabel
        Field {
            id: userField
            width: parent.width
            fill: Theme.surfaceContainerHighest
            placeholder: root.userPlaceholder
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
