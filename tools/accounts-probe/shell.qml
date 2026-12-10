//@ pragma UseQApplication
import Quickshell
import Quickshell.Io
import QtQuick
import "qml/core"
import "qml/designs/minimal"
import "qml/designs/minimal/accounts"
import "qml/modules/accounts"

// tools/accounts-probe: see run.sh.
ShellRoot {
    id: root

    function log(s) {
        console.log("PROBE " + s);
    }
    property int phase: 0
    property var got: []
    property bool vaultUp: false
    // The fake vault's answers to the fill requests, in turn.
    property var replies: [
        {
            type: "failed",
            op: "fill_request",
            error: "busy: another fill is open"
        },
        {
            type: "failed",
            op: "fill_request",
            error: "cancelled"
        }
    ]
    property var focusAtSend: []

    // Whether an item under `item` with text `t` is visible (null: none).
    function findText(item, t) {
        if (item.text === t)
            return item.visible;
        for (const c of item.children ?? []) {
            const v = findText(c, t);
            if (v !== null)
                return v;
        }
        return null;
    }

    SharedAccounts {
        id: shared
    }
    // A form's page: told to the vault once it answers.
    VaultFill {
        page: "https://music.example.org"
    }

    // A fake vault: says hello, records what a form sends.
    SocketServer {
        active: root.vaultUp
        path: Paths.socket("vault")
        handler: Socket {
            id: conn
            parser: SplitParser {
                onRead: line => {
                    const m = JSON.parse(line);
                    if (m.type === "hello") {
                        conn.write(JSON.stringify({
                            type: "hello",
                            version: 1
                        }) + "\n");
                        conn.flush();
                    }
                    root.got = root.got.concat([line]);
                    if (m.type === "fill_request") {
                        root.focusAtSend = root.focusAtSend.concat([up.children[0].children[1].children[0].children[0].focused]);
                        conn.write(JSON.stringify(root.replies.shift()) + "\n");
                        conn.flush();
                    }
                }
            }
        }
    }

    FloatingWindow {
        id: win
        // The form 620 wide, as in the mockup (Welcome.dc.html VS1).
        implicitWidth: 668
        implicitHeight: 860
        visible: true
        color: Theme.surface

        Rectangle {
            id: page
            anchors.fill: parent
            color: Theme.surface
        }
        Column {
            parent: page
            x: Look.space.xl
            y: Look.space.xl
            width: parent.width - 2 * Look.space.xl
            spacing: Look.space.lg

            AccountSharedChoice {
                id: choice
                width: parent.width
                shared: shared.first("nextcloud")
                appName: "Calendar"
            }
            AccountShareBox {
                id: box
                width: parent.width
                apps: "Files, sync"
            }
            AccountUserPass {
                id: up
                width: parent.width
                fillClass: "spectra-music"
                fillUrl: "https://music.example.org"
                fillApp: "Music"
            }
            // An account that uses a shared one: the app hides the frame's
            // Sign in / Sign out / Remove (and shows its own).
            AccountDetailFrame {
                id: detail
                width: parent.width
                height: 220
                actionsShown: false
                account: ({
                        name: "work",
                        display_name: "Work calendar",
                        auth: "basic",
                        login: "ok",
                        source: "app"
                    })
                subtitle: "CalDAV · uses Alice Example on cloud.example.org"
            }
        }
    }

    Timer {
        interval: 400
        running: true
        repeat: true
        onTriggered: {
            const fill = up.fillButton;
            const userW = up.children[0].children[1].children[0].children[0].width;
            switch (root.phase++) {
            case 0:
                log("shared accounts=" + shared.accounts.length + " first=" + (shared.first("nextcloud")?.user ?? "none"));
                log("choice visible=" + choice.visible + " useShared=" + choice.useShared + " who=" + choice.who);
                log("box checked=" + box.checked);
                log("fill without vault shown=" + fill.shown + " visible=" + fill.visible + " stacked=" + up.stacked + " user field=" + userW + " of " + up.width);
                choice.children[1].clicked();
                box.checked = !box.checked;
                root.vaultUp = true;
                break;
            case 1:
                log("after picking separately useShared=" + choice.useShared + " box=" + box.checked);
                break;
            case 16:
                log("fill with vault shown=" + fill.shown + " stacked=" + up.stacked + " user field=" + userW + " button=" + fill.width + "x" + fill.height + " of " + up.width);
                log("detail actions shown=" + detail.actionsShown + ", Sign in visible=" + root.findText(detail, "Sign in again"));
                if (Quickshell.env("PROBE_OUT"))
                    log("grab=" + page.grabToImage(r => root.log("saved=" + r.saveToFile(Quickshell.env("PROBE_OUT")))));
                fill.clicked();
                break;
            case 18:
                log("vault got " + JSON.stringify(root.got));
                log("fill_page told=" + root.got.some(l => JSON.parse(l).type === "fill_page" && JSON.parse(l).url === "https://music.example.org"));
                log("user field focused at send=" + JSON.stringify(root.focusAtSend) + " error=" + fill.error + " waiting=" + fill.waiting);
                fill.clicked();
                break;
            case 19:
                log("after cancelled error=\"" + fill.error + "\" waiting=" + fill.waiting);
                // A newer file version reads as none.
                writer.setText(JSON.stringify({
                    version: 2,
                    accounts: [
                        {
                            name: "x",
                            kind: "nextcloud"
                        }
                    ]
                }));
                break;
            case 22:
                log("after version 2 accounts=" + shared.accounts.length + " choice visible=" + choice.visible);
                Qt.quit();
                break;
            }
        }
    }
    FileView {
        id: writer
        path: Paths.stateDir + "/accounts.json"
        atomicWrites: true
    }
}
