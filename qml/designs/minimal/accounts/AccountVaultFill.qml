import QtQuick
import "../../../core"
import "../../../modules/accounts"
import "../blocks"
import ".."

// The "Fill from vault" button beside a sign-in form's user field (173
// VS1): shown only while the vault answers; a press asks the vault to
// fill this window (its class) for the server (url) in its own sheet.
//   cls, url; shown (read; `force` shows it without a vault, for pages)
Button {
    id: root

    property string cls: ""
    property string url: ""
    property bool force: false
    readonly property bool shown: cls !== "" && (force || vault.available)

    visible: shown
    kind: "tonal"
    icon: "key"
    text: "Fill from vault"
    onClicked: vault.request(cls, url)

    VaultFill {
        id: vault
    }
}
