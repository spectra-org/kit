//@ pragma UseQApplication
import Quickshell
import QtQuick
import QtQuick.Window
import "qml/core"
import "qml/designs/minimal"
import "qml/designs/minimal/blocks"
import "qml/designs/minimal/accounts"

// tools/accounts-tab-probe: see run.sh. An app-shaped add form (a kind
// step, a server step with every shared piece, a sign-in step) and a
// detail frame; each page's Tab chain against the expected stops.
ShellRoot {
    id: root

    property int phase: 0
    property bool failed: false
    property bool detailShown: false

    function log(s) {
        console.log("PROBE " + s);
    }
    function fail(s) {
        failed = true;
        log("FAIL " + s);
    }

    // A stop's name: the objectNames from the page down to it, then its
    // accessible name ("login/user", "test:Test connection").
    function describe(item) {
        const names = [];
        for (let p = item; p && p !== page; p = p.parent)
            if (p.objectName !== "")
                names.unshift(p.objectName);
        const a = item.Accessible?.name ?? "";
        return names.join("/") + (a !== "" ? ":" + a : "");
    }
    function shown(item) {
        if (!item.visible || !item.enabled || item.width <= 0 || item.height <= 0)
            return false;
        for (let p = item; p && p !== page; p = p.parent)
            if (p.opacity <= 0)
                return false;
        return true;
    }
    // The whole Tab cycle from the page (forward or back).
    function chain(forward) {
        const out = [];
        const first = page.nextItemInFocusChain(forward);
        let cur = first;
        for (let i = 0; i < 60 && cur; i++) {
            out.push(cur);
            cur = cur.nextItemInFocusChain(forward);
            if (cur === first)
                break;
        }
        return out;
    }
    // Rows by overlapping vertical extents, then left to right.
    function before(a, b) {
        const pa = a.mapToItem(page, 0, 0), pb = b.mapToItem(page, 0, 0);
        const sameRow = pa.y < pb.y + b.height && pb.y < pa.y + a.height;
        return sameRow ? pa.x < pb.x : pa.y < pb.y;
    }
    function check(name, want, firstWant) {
        const fwd = chain(true);
        const back = chain(false);
        const got = fwd.map(describe);
        log(name + " tab: " + JSON.stringify(got));
        if (JSON.stringify(got) !== JSON.stringify(want))
            fail(name + ": want " + JSON.stringify(want));
        for (let i = 0; i < fwd.length; i++) {
            if (!shown(fwd[i]))
                fail(name + ": a hidden or disabled stop " + got[i]);
            if (i > 0 && !before(fwd[i - 1], fwd[i]))
                fail(name + ": " + got[i] + " comes before " + got[i - 1] + " on screen");
        }
        // Shift+Tab: the same cycle backwards.
        const rev = back.map(describe).reverse();
        const k = rev.indexOf(got[0]);
        const rot = k < 0 ? rev : rev.slice(k).concat(rev.slice(0, k));
        if (JSON.stringify(rot) !== JSON.stringify(got))
            fail(name + ": Shift+Tab goes " + JSON.stringify(back.map(describe)));
        if (firstWant === undefined)
            return;
        const focused = win.activeFocusItem ? describe(win.activeFocusItem) : "none";
        log(name + " opened with the focus on " + focused);
        if (focused !== firstWant)
            fail(name + ": the focus opened on " + focused + ", want " + firstWant);
    }

    QtObject {
        id: fake
        property var signin: null
        property var check: null
        property int added: 0
        function test(v) {
        }
        function add(v, cb) {
            added++;
        }
        function login(n, v, cb) {
        }
        function cancel() {
        }
        function errorText(k) {
            return k;
        }
    }

    Window {
        id: win
        width: 668
        height: 880
        visible: true
        color: Theme.surface
        Component.onCompleted: requestActivate()

        Item {
            id: page
            anchors.fill: parent
            anchors.margins: Look.space.xl

            AccountServiceAdd {
                id: form
                visible: !root.detailShown
                anchors.fill: parent
                service: fake
                name: "music"
                testStep: 2
                lastStep: 3
                testable: url.text !== ""
                labels: ["Kind", "Server", "Sign in"]
                title: "Add an account"
                primaryText: step === 3 ? "Add" : "Next"

                Grid {
                    visible: form.step === 1
                    width: parent.width
                    columns: 2
                    columnSpacing: Look.space.md

                    AccountKindTile {
                        objectName: "kindA"
                        width: (form.formWidth - Look.space.md) / 2
                        title: "Subsonic"
                        selected: true
                        onClicked: form.flow.chose(true)
                    }
                    AccountKindTile {
                        objectName: "kindB"
                        width: (form.formWidth - Look.space.md) / 2
                        title: "Audiobookshelf"
                        onClicked: form.flow.chose(true)
                    }
                }
                Column {
                    visible: form.step === 2
                    enabled: form.step === 2
                    width: parent.width
                    spacing: Look.space.md

                    AccountSharedChoice {
                        objectName: "shared"
                        width: parent.width
                        shared: ({
                                name: "nextcloud",
                                user: "alice",
                                url: "https://cloud.example.org"
                            })
                        useShared: false
                        appName: "Music"
                    }
                    Row {
                        width: parent.width
                        spacing: Look.space.md

                        AccountFormField {
                            width: (parent.width - Look.space.md) * 2 / 3
                            label: "Server address"
                            Field {
                                id: url
                                objectName: "url"
                                width: parent.width
                                text: "https://music.example.org"
                            }
                        }
                        AccountFormField {
                            width: (parent.width - Look.space.md) / 3
                            label: "Name"
                            Field {
                                objectName: "name"
                                width: parent.width
                            }
                        }
                    }
                    AccountUserPass {
                        objectName: "login"
                        width: parent.width
                        fillClass: "spectra-probe"
                        fillUrl: url.text
                        fillForce: true
                    }
                    AccountSwitch {
                        id: proxySwitch
                        objectName: "proxy"
                        width: parent.width
                        text: "A login page in front"
                        checked: true
                    }
                    AccountUserPass {
                        objectName: "proxyLogin"
                        visible: proxySwitch.checked
                        width: parent.width
                        fillClass: ""
                    }
                    AccountShareBox {
                        objectName: "share"
                        width: parent.width
                    }
                    AccountTestRow {
                        objectName: "test"
                        add: form
                        width: parent.width
                    }
                }
                Column {
                    visible: form.step === 3
                    width: parent.width
                    spacing: Look.space.md

                    Segmented {
                        objectName: "method"
                        interactive: true
                        tabStop: true
                        options: [
                            {
                                icon: "open_in_browser",
                                text: "Browser"
                            },
                            {
                                icon: "key",
                                text: "Token"
                            }
                        ]
                        current: 1
                    }
                    AccountFormField {
                        width: parent.width
                        label: "Token"
                        Field {
                            objectName: "token"
                            width: parent.width
                            password: true
                        }
                    }
                }
            }

            AccountDetailFrame {
                id: detail
                visible: root.detailShown
                anchors.fill: parent
                account: ({
                        name: "music",
                        auth: "basic",
                        login: "ok",
                        source: "app"
                    })
                webShown: true
                webName: "Open in browser"
                problem: true
                problemText: "Signed out"
                fixText: "Fix it"

                AccountSwitch {
                    objectName: "auto"
                    width: parent.width
                    text: "Sync automatically"
                }
            }
        }
    }

    Timer {
        interval: 300
        running: true
        repeat: true
        onTriggered: {
            switch (root.phase++) {
            case 2:
                root.check("kinds", ["kindA:Subsonic", "kindB:Audiobookshelf", ":Cancel", ":Next"], "kindA:Subsonic");
                form.step = 2;
                break;
            case 4:
                root.check("server", ["shared:Use your Nextcloud account", "shared:Sign in separately", "url", "name", "login/user", "login/fill:Fill from vault", "login/password", "proxy:A login page in front", "proxyLogin/user", "proxyLogin/password", "share:Let my other apps use this account", "test:Test connection", "test:Continue without testing", ":Back"], "url");
                form.step = 3;
                break;
            case 6:
                root.check("sign-in", ["method", "token", ":Back", ":Add"], "token");
                // Esc goes back a step; Enter on the last field submits.
                form.flow.handle({
                    key: Qt.Key_Escape,
                    accepted: false
                });
                if (form.step !== 2)
                    root.fail("Esc on the sign-in left the step at " + form.step);
                form.step = 3;
                break;
            case 7:
                form.flow.handle({
                    key: Qt.Key_Return,
                    accepted: false
                });
                root.log("Enter on the last field: added=" + fake.added);
                if (fake.added !== 1)
                    root.fail("Enter on the last field did not submit");
                root.detailShown = true;
                break;
            case 9:
                root.check("detail", [":Open in browser", ":Fix it", "auto:Sync automatically", ":Test connection", ":Sign in again", ":Sign out", ":Remove"]);
                root.log(root.failed ? "FAILED" : "all pages ok");
                root.log("done");
                Qt.quit();
                break;
            }
        }
    }
}
