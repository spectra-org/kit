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

    SharedAccounts {
        id: shared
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
                }
            }
        }
    }

    FloatingWindow {
        id: win
        implicitWidth: 760
        implicitHeight: 620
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
            }
        }
    }

    Timer {
        interval: 400
        running: true
        repeat: true
        onTriggered: {
            const fill = up.children[0].children[1].children[0].children[1];
            switch (root.phase++) {
            case 0:
                log("shared accounts=" + shared.accounts.length + " first=" + (shared.first("nextcloud")?.user ?? "none"));
                log("choice visible=" + choice.visible + " useShared=" + choice.useShared + " who=" + choice.who);
                log("box checked=" + box.checked);
                log("fill without vault shown=" + fill.shown + " visible=" + fill.visible);
                choice.children[1].clicked();
                box.checked = !box.checked;
                root.vaultUp = true;
                break;
            case 1:
                log("after picking separately useShared=" + choice.useShared + " box=" + box.checked);
                break;
            case 16:
                log("fill with vault shown=" + fill.shown);
                if (Quickshell.env("PROBE_OUT"))
                    log("grab=" + page.grabToImage(r => root.log("saved=" + r.saveToFile(Quickshell.env("PROBE_OUT")))));
                fill.clicked();
                break;
            case 18:
                log("vault got " + JSON.stringify(root.got));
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
            case 21:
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
