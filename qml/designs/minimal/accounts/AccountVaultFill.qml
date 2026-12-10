import QtQuick
import "../../../core"
import "../../../modules/accounts"
import "../blocks"
import ".."

// The "Fill from vault" button beside a sign-in form's user field (173
// VS1): shown only while the vault answers; a press runs `asked()` (the
// form focuses its user field: the vault types there), then asks the vault
// to fill this window (its class) for the server (url) in its own sheet.
//   cls, url, app (the name the sheet shows); force: show it without a
//   vault (pages); (read) shown, waiting, error; asked()
Button {
    id: root

    property string cls: ""
    property string url: ""
    property string app: ""
    property bool force: false
    readonly property bool shown: cls !== "" && (force || vault.available)
    readonly property bool waiting: vault.waiting
    readonly property string error: vault.error

    signal asked

    visible: shown
    enabled: !vault.waiting
    kind: "tonal"
    icon: "key"
    text: "Fill from vault"
    onClicked: {
        root.asked();
        vault.request(cls, url, app);
    }

    VaultFill {
        id: vault
    }
}
