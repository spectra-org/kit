pragma Singleton

import Quickshell
import Quickshell.Io
import QtQuick

// The environment the shell was started with, before shell.qml's `Env`
// pragmas changed it. /proc/self/environ keeps the start-up block.
// Apps the shell starts get these values back, so the shell's own Qt
// settings don't leak into them.
Singleton {
    id: root

    // Variables shell.qml overrides with `//@ pragma Env`.
    readonly property var overridden: ["QT_QPA_PLATFORMTHEME", "SPECTRA_THEME_SOURCE"]
    // Lists what `spectra shell` added for qs alone (mesa_glthread,
    // QSG_RHI_BACKEND): unset again for the apps.
    readonly property string marker: "SPECTRA_SHELL_ENV"

    FileView {
        id: environ
        path: "/proc/self/environ"
        blockLoading: true
    }

    // {NAME: original value, or null if it was unset}: pass as
    // execDetached's `environment`.
    readonly property var restore: {
        const start = {};
        for (const v of (environ.text() ?? "").split("\0")) {
            const i = v.indexOf("=");
            if (i > 0)
                start[v.substring(0, i)] = v.substring(i + 1);
        }
        const out = {};
        for (const name of overridden)
            out[name] = start[name] ?? null;
        if (start[marker] !== undefined) {
            for (const name of start[marker].split(","))
                if (name !== "")
                    out[name] = null;
            out[marker] = null;
        }
        return out;
    }
}
