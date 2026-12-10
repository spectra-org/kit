import Quickshell
import QtQuick
import "../../core"
import "accounts.js" as Accounts

// "Fill from vault" for a sign-in form (173 VS1, VA1): a connection to the
// vault's service from this window's own qs process (the vault checks the
// sender against the focused window, so never relay it through a
// service), held while the form is open, never starting the vault.
// `request` asks the vault to open its own fill sheet for this window,
// pre-searched by the server; after the user confirms there, it types
// user, Tab, password into the focused field (focus the user field first;
// it never presses Enter). Only `done` / `failed` come back, after the
// whole fill; an older vault answers nothing (a quiet timeout).
//   available: the vault answers (the button shows only then)
//   waiting:   a request is out
//   error:     the last failure in words ("" : none, or cancelled)
//   request(cls, url, app): cls the window's class, url the server, app
//              the name the sheet shows (optional); filled() on done
//   page:      the server the form signs in to ("" : none): told to the
//              vault (`fill_page`, by this process), so its autofill offers
//              that server's logins at the form's fields as on a web page
Scope {
    id: root

    readonly property bool available: link.connected && link.versionOk
    property bool waiting: false
    property string error: ""
    // The vault's sheet waits for the user: generous.
    property int timeoutMs: 180000
    property string page: ""

    signal filled

    function announce(): void {
        if (link.connected && link.versionOk)
            link.send(Accounts.fillPage(page));
    }
    onPageChanged: settle.restart()

    function request(cls: string, url: string, app: string): void {
        error = "";
        waiting = true;
        timeout.restart();
        link.send(Accounts.fillRequest(cls, url, app));
    }

    ServiceLink {
        id: link
        app: "vault"
        client: Accounts.vaultClient
        label: "fill from vault"
        retryMs: 5000
        onHello: ok => {
            if (ok && root.page !== "")
                root.announce();
        }
        onMessage: msg => {
            if (msg.op !== "fill_request" || (msg.type !== "done" && msg.type !== "failed"))
                return;
            root.waiting = false;
            timeout.stop();
            if (msg.type === "done")
                root.filled();
            else
                root.error = Accounts.fillError(msg.error ?? "");
        }
        onLost: {
            root.waiting = false;
            timeout.stop();
        }
    }
    // Typing in the address: tell the vault once it rests.
    Timer {
        id: settle
        interval: 400
        onTriggered: root.announce()
    }
    Timer {
        id: timeout
        interval: root.timeoutMs
        onTriggered: root.waiting = false
    }
}
