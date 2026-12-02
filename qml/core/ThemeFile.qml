pragma Singleton
pragma ComponentBehavior: Bound

import Quickshell
import Quickshell.Io
import QtQuick

// The look every app with this kit shares: Spectra's daemon writes the
// resolved scheme and look to $XDG_STATE_HOME/spectra/theme.json, and Theme
// and Look read it from here, watched, so the shell and the music app repaint
// together. Without it (no Spectra), an app may name its own file
// (`fallback`); without either, the built-in default. Data only.
Singleton {
    id: root

    // An app's own theme file, used only while Spectra's is missing.
    property string fallback: ""

    // Gallery only: a fixed {scheme, colours, style, font}.
    property var fake: null
    // The parsed file that applies, or null.
    // The shell's own copy from the daemon's state, so a new wallpaper and its
    // colours arrive in the same message instead of waiting for the file; the
    // file stays for other apps (music) and for when the daemon is gone.
    property var live: null
    readonly property var data: fake ?? (live !== null ? Object.assign({}, main.parsed ?? {}, live) : null) ?? main.parsed ?? (fallback !== "" ? other.parsed : null)

    component Watched: FileView {
        property var parsed: null
        watchChanges: true
        printErrors: false
        onFileChanged: reload()
        onLoaded: {
            try {
                parsed = JSON.parse(text());
            } catch (e) {
                parsed = null;
            }
        }
        onLoadFailed: parsed = null
    }

    Watched {
        id: main
        path: Paths.stateDir + "/theme.json"
    }
    Watched {
        id: other
        path: root.fallback
    }
    // A file that is not there yet (Spectra starting later) is looked for
    // again now and then.
    Timer {
        interval: 3000
        repeat: true
        running: main.parsed === null
        onTriggered: {
            main.reload();
            if (root.fallback !== "")
                other.reload();
        }
    }
}
