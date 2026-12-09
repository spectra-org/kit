pragma Singleton

import Quickshell
import QtQuick

// Starting an app outside the starter's cgroup: in its own transient
// systemd scope under app.slice (app-spectra-<id>-<random>.scope, the XDG
// scheme other launchers use), so restarting the service that runs the
// shell does not kill it. Without systemd-run or a user manager the argv
// runs as is. The shell's own launcher does the same in Rust
// (spectra_core::launch); keep the unit names alike.
Singleton {
    // `systemd-run --scope` makes the scope, then execs the argv in place.
    readonly property string script: "u=$1; shift; " + "if [ -S \"${XDG_RUNTIME_DIR:-/nonexistent}/systemd/private\" ] && command -v systemd-run >/dev/null 2>&1; then " + "exec systemd-run --user --scope --slice=app.slice --unit=\"$u\" --collect --quiet -- \"$@\"; fi; " + "exec \"$@\""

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
}
