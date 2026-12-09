pragma Singleton

import Quickshell
import QtQuick

// Starting an app outside the starter's cgroup: in its own transient
// systemd scope under app.slice (app-spectra-<id>-<random>.scope, the XDG
// scheme other launchers use), so restarting the service that runs the
// shell does not kill it. Without systemd-run or a user manager, or when
// systemd-run fails before the app runs, the argv runs directly. The
// shell's Rust launcher does the same; keep the two alike.
Singleton {
    // `systemd-run --scope` makes the scope, then execs in place: a small sh
    // deletes the marker and execs the app. A marker still there afterwards
    // means the app never ran (logged once, then started directly). The
    // outer sh waits for the app; only it stays in the starter's cgroup.
    readonly property string script: "u=$1; shift; " + "if [ -S \"${XDG_RUNTIME_DIR:-/nonexistent}/systemd/private\" ] && command -v systemd-run >/dev/null 2>&1 " + "&& m=$(mktemp \"$XDG_RUNTIME_DIR/.spectra-launch-XXXXXXXX\"); then " + "systemd-run --user --scope --slice=app.slice --unit=\"$u\" --collect --quiet -- sh -c 'rm -f \"$0\"; exec \"$@\"' \"$m\" \"$@\"; rc=$?; " + "[ -e \"$m\" ] || exit $rc; rm -f \"$m\"; " + "echo \"spectra: systemd-run failed for $u; starting it directly\" >&2; fi; " + "exec \"$@\""

    // The id escaped like systemd-escape, `-` included (it separates the
    // scheme's fields).
    function unitName(name: string, random: real): string {
        let id = name.endsWith(".desktop") ? name.slice(0, -8) : name;
        if (id === "")
            id = "app";
        let esc = "";
        for (const c of id) {
            if (esc.length > 200)
                break;
            if (/[A-Za-z0-9:_.]/.test(c)) {
                esc += c;
                continue;
            }
            // Its UTF-8 bytes: %XX from encodeURIComponent, else one ASCII byte.
            const e = encodeURIComponent(c);
            const bytes = e.startsWith("%") ? e.split("%").slice(1) : [c.charCodeAt(0).toString(16)];
            for (const b of bytes)
                esc += "\\x" + b.toLowerCase().padStart(2, "0");
        }
        return "app-spectra-" + esc + "-" + (random >>> 0).toString(16).padStart(8, "0") + ".scope";
    }

    // The argv for execDetached (its environment and workingDirectory apply
    // as before): `argv` in a scope named after `name`.
    function command(name: string, argv: var): var {
        const random = Math.floor(Math.random() * 0x100000000);
        return ["sh", "-c", script, "sh", unitName(name, random), ...Array.from(argv)];
    }

    // A link opened like Qt.openUrlExternally, but through xdg-open in its
    // own scope (a browser it starts stays out of the starter's cgroup),
    // with the session's own environment (SessionEnv), from HOME.
    function openUrl(url: string): void {
        if (url === "")
            return;
        Quickshell.execDetached({
            command: command("xdg-open", ["xdg-open", url]),
            workingDirectory: Quickshell.env("HOME"),
            environment: SessionEnv.restore
        });
    }
}
