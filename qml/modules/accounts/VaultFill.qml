import Quickshell
import QtQuick
import "../../core"
import "accounts.js" as Accounts

// "Fill from vault" for a sign-in form (173 VS1, VA1): a connection to the
// vault's service while the form is open, never starting it. `request`
// asks the vault to open its own fill sheet for this window, pre-searched
// by the server; the vault types into the form after the user confirms
// there. Nothing comes back over the socket.
//   available: the vault answers (the button shows only then)
//   request(cls, url): cls the form window's class, url the server
Scope {
    id: root

    readonly property bool available: link.connected && link.versionOk

    function request(cls: string, url: string): void {
        link.send(Accounts.fillRequest(cls, url));
    }

    ServiceLink {
        id: link
        app: "vault"
        client: Accounts.vaultClient
        label: "fill from vault"
        retryMs: 5000
    }
}
