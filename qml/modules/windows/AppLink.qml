pragma ComponentBehavior: Bound

import Quickshell
import Quickshell.Io
import QtQuick
import "../../core"

// An app that is its own Quickshell process (music, calendar):
// `qs -p <app dir>/<name>-app.qml`, its own Quickshell instance
// (its own ShellId, addressed by that path, so its IPC never meets the
// shell's). Data only.
//
// In the shell: call(verb) asks a running app over IPC (`qs ipc -p <entry>
// call <name>app toggle|open|close`); when none answers, toggle and open
// start it detached in its own systemd scope (AppScope;
// Quickshell.execDetached, the session's own
// environment, SessionEnv; output to <name>/app.log in the state dir).
// In the app: claim() checks for an older app instance (`qs list -p
// <entry>`); if there is one, it is raised and this one quits, so one app
// runs however it was started (two at once: the older, then lower pid,
// stays).
// Builds: an instance started from another entry (another store
// path after an update, the dev checkout) is another build. The shell never
// asks it; it starts the app from its own entry, whose claim() has the
// older one of another build quit (the newest request wins), so an update
// takes effect without a manual quit.
//
// qs is this process's own executable as started (/proc/self/cmdline's
// argv[0]), so the shell and the app run the same Quickshell.
//   name:    "music" | "calendar": the entry <name>-app.qml, the IPC target
//            <name>app, SPECTRA_<NAME>_APP=1 in the app,
//            SPECTRA_<NAME>_SHELL_DIR, apps/<name>/shell, <name>/app.log
//   entry:   the app's entry file
//   claimed(): this app is the one (claim() found no older instance)
Scope {
    id: root

    property string name: ""
    readonly property string envName: name.toUpperCase()
    readonly property string target: name + "app"

    // The app's entry: in the app its own; in the shell
    // SPECTRA_<NAME>_SHELL_DIR, else beside the shell dir (<repo or
    // share>/apps/<name>/shell).
    readonly property bool inApp: Quickshell.env("SPECTRA_" + envName + "_APP") === "1"
    readonly property string appDir: {
        if (inApp)
            return Quickshell.shellDir;
        const e = Quickshell.env("SPECTRA_" + envName + "_SHELL_DIR");
        if (e)
            return e;
        const s = Quickshell.shellDir.replace(/\/+$/, "");
        return s.substring(0, s.lastIndexOf("/")) + "/apps/" + name + "/shell";
    }
    readonly property string entry: appDir + "/" + name + "-app.qml"

    FileView {
        id: cmdline
        path: "/proc/self/cmdline"
        blockLoading: true
    }
    readonly property string qs: (cmdline.text() ?? "").split("\0")[0] || "qs"

    signal claimed

    // --- The shell side ------------------------------------------------------

    // Verbs asked while a call runs: only the last one counts.
    property string pendingVerb: ""
    property string verb: ""
    function call(v: string): void {
        if (ipc.running || look.running) {
            pendingVerb = v;
            return;
        }
        verb = v;
        look.running = true;
    }
    // An app of another build (another store path after an update,
    // the dev checkout) is never asked: a new one starts from our entry and
    // has it quit (claim() below). Else the running one is asked.
    Process {
        id: look
        command: [root.qs, "list", "-a", "-j"]
        stdout: StdioCollector {
            id: lookOut
        }
        onExited: code => {
            const other = root.otherBuilds(code === 0 ? lookOut.text : "[]", root.entry);
            if (other.length > 0 && root.verb !== "close" && root.verb !== "quit") {
                console.log(root.name + ": the running " + root.name + " app is another build (" + other[0].config_path + "); starting this one");
                root.start();
                root.next();
                return;
            }
            ipc.command = [root.qs, "ipc", "-p", root.entry, "call", root.target, root.verb];
            ipc.running = true;
        }
    }
    // The instances of this app (its shell id, spectra-<name>) whose entry
    // is not `entry`: another build.
    function otherBuilds(text: string, entry: string): var {
        let all = [];
        try {
            all = JSON.parse(text);
        } catch (e) {
            all = [];
        }
        return (Array.isArray(all) ? all : []).filter(i => i.shell_id === "spectra-" + name && i.config_path !== entry);
    }
    function next(): void {
        if (pendingVerb !== "") {
            const v = pendingVerb;
            pendingVerb = "";
            Qt.callLater(() => call(v));
        }
    }
    Process {
        id: ipc
        // qs ipc exits non-zero when no instance of the entry runs.
        onExited: code => {
            if (code !== 0 && root.verb !== "close" && root.verb !== "quit")
                root.start();
            root.next();
        }
    }
    function start(): void {
        console.log(name + ": starting the " + name + " app");
        Quickshell.execDetached({
            // Its own scope: a restart of the shell's service leaves it running.
            command: AppScope.command("spectra-" + name, ["sh", "-c", "mkdir -p \"$1\" && exec \"$2\" -p \"$3\" >\"$1/app.log\" 2>&1", "sh", Paths.stateDir + "/" + name, root.qs, root.entry]),
            environment: SessionEnv.restore
        });
    }

    // --- The app side --------------------------------------------------------

    function claim(): void {
        list.running = true;
    }
    Process {
        id: list
        command: [root.qs, "list", "-a", "-j"]
        stdout: StdioCollector {
            id: listOut
        }
        onExited: code => {
            const d = root.decide(code === 0 ? listOut.text : "[]", Quickshell.processId);
            for (const s of d.stale) {
                // Another build of the app (another store path, the dev
                // checkout) quits (its window memory is written as it goes);
                // this one, the newer request, takes over.
                console.log(root.name + ": the " + root.name + " app of another build runs (pid " + s.pid + ", " + s.config_path + "); it quits");
                Quickshell.execDetached([root.qs, "ipc", "--pid", String(s.pid), "call", root.target, "quit"]);
            }
            if (d.newer !== null) {
                console.log(root.name + ": a newer " + root.name + " app of another build starts (pid " + d.newer.pid + "); this one quits");
                Qt.quit();
                return;
            }
            const older = d.older;
            if (older.length === 0) {
                root.claimed();
                return;
            }
            console.log(root.name + ": the " + root.name + " app already runs (pid " + older[0].pid + "); raising it");
            raise.command = [root.qs, "ipc", "--pid", String(older[0].pid), "call", root.target, "open"];
            raise.running = true;
        }
    }
    Process {
        id: raise
        onExited: Qt.quit()
    }

    // What claim() does, from `qs list -a -j` (pure, for the probe): the
    // instances of this app (same shell id as `me`'s) split into `older`
    // of the same build (raised, this one quits: oldest wins), `stale` of
    // another build started before this one (they quit: the newest request
    // wins) and `newer`, one of another build started after this one (this
    // one quits).
    function decide(text: string, me: int): var {
        let all = [];
        try {
            all = JSON.parse(text);
        } catch (e) {
            all = [];
        }
        if (!Array.isArray(all))
            all = [];
        const mine = all.find(i => i.pid === me);
        const out = {
            older: [],
            stale: [],
            newer: null
        };
        if (mine === undefined)
            return out;
        const key = i => [String(i.launch_time ?? ""), Number(i.pid ?? 0)];
        const before = i => {
            const a = key(i), b = key(mine);
            return a[0] < b[0] || (a[0] === b[0] && a[1] < b[1]);
        };
        for (const i of all) {
            if (i.pid === me || i.shell_id !== mine.shell_id)
                continue;
            if (i.config_path === mine.config_path) {
                if (before(i))
                    out.older.push(i);
            } else if (before(i))
                out.stale.push(i);
            else if (out.newer === null)
                out.newer = i;
        }
        if (out.newer !== null)
            out.stale = [];
        return out;
    }
}
