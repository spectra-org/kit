pragma ComponentBehavior: Bound

import Quickshell
import Quickshell.Io
import QtQuick

// A line-JSON connection to an app's service (`spectra-<app>`, its socket
// from Paths.socket): says `hello` as `client`, checks the protocol version
// and tries again every `retryMs` while none answers. Data only.
//   hello(ok):    the service's hello (ok: its protocol is ours)
//   message(msg): everything else, once the version fits (`bye` always)
//   lost():       the connection went (or never came)
//   retried():    each try while none answers
//   start():      starts the service unless it answers or a start is under
//                 way (then false): the systemd unit with SPECTRA_SERVICES=
//                 systemd, else the binary detached: $<binEnv>, else
//                 spectra-<app> on PATH, else beside the shell dir (the
//                 package's bin, the repo's target/debug); output to
//                 <state>/<app>/service.log
Scope {
    id: root

    required property string app
    property string client: "shell"
    // The log prefix.
    property string label: app
    property int retryMs: 2000
    // The variable naming the service's binary.
    property string binEnv: ""

    property var sock: null
    readonly property bool connected: sock !== null && sock.connected
    property bool versionOk: true
    // A start was asked for lately (shows as connecting, not as missing).
    property bool starting: false
    readonly property string stateDir: Paths.stateDir + "/" + app

    signal hello(bool ok)
    signal message(var msg)
    signal lost
    signal retried

    function send(obj: var): void {
        if (!connected)
            return;
        sock.write(JSON.stringify(obj) + "\n");
        sock.flush();
    }

    function start(): bool {
        if (connected || starting)
            return false;
        starting = true;
        startedTimer.restart();
        const bin = "spectra-" + app;
        const script = "[ \"$SPECTRA_SERVICES\" = systemd ] && systemctl --user --no-block start " + bin + ".service && exit 0; " + "mkdir -p \"$2\" || exit 1; b=\"$1\"; " + "[ -n \"$b\" ] || b=$(command -v " + bin + "); " + "if [ -z \"$b\" ]; then for c in \"$3/../../../bin/" + bin + "\" \"$3/../../../target/debug/" + bin + "\" \"$3/../target/debug/" + bin + "\"; do " + "if [ -x \"$c\" ]; then b=\"$c\"; break; fi; done; fi; " + "exec \"${b:-" + bin + "}\" serve >>\"$2/service.log\" 2>&1";
        Quickshell.execDetached(["sh", "-c", script, "sh", binEnv ? Quickshell.env(binEnv) || "" : "", stateDir, Quickshell.shellDir.replace(/\/+$/, "")]);
        return true;
    }

    onConnectedChanged: {
        if (connected)
            starting = false;
    }

    function handle(line: string): void {
        if (!line)
            return;
        let msg;
        try {
            msg = JSON.parse(line);
        } catch (e) {
            console.warn(label + ": bad json from the service");
            return;
        }
        if (msg.type === "hello") {
            versionOk = msg.version === 1;
            if (!versionOk)
                console.warn(label + ": service protocol mismatch");
            hello(versionOk);
        } else if (versionOk || msg.type === "bye") {
            message(msg);
        }
    }

    function drop(): void {
        versionOk = true;
        lost();
    }

    Timer {
        id: startedTimer
        interval: 10000
        onTriggered: root.starting = false
    }

    // A fresh Socket per try (a failed connect never resets one).
    Instantiator {
        id: factory
        active: true
        model: 1

        delegate: Socket {
            path: Paths.socket(root.app)
            connected: true

            parser: SplitParser {
                onRead: data => root.handle(data)
            }
            onConnectedChanged: {
                if (connected) {
                    write(JSON.stringify({
                        type: "hello",
                        client: root.client
                    }) + "\n");
                    flush();
                } else {
                    root.drop();
                }
            }
            onError: root.drop()
        }

        onObjectAdded: (index, object) => root.sock = object
        onObjectRemoved: (index, object) => {
            if (root.sock === object)
                root.sock = null;
        }
    }

    Timer {
        interval: root.retryMs
        repeat: true
        running: !root.connected
        onTriggered: {
            root.retried();
            factory.active = false;
            factory.active = true;
        }
    }
}
