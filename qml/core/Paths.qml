pragma Singleton

import Quickshell
import QtQuick

// Where Spectra and its apps keep state and find their services' sockets.
Singleton {
    // $XDG_STATE_HOME/spectra (else ~/.local/state/spectra).
    readonly property string stateDir: (Quickshell.env("XDG_STATE_HOME") || Quickshell.env("HOME") + "/.local/state") + "/spectra"

    // A service's socket: <SPECTRA_SOCKET>-<app> when set, else
    // $XDG_RUNTIME_DIR/spectra-<app>.sock.
    function socket(app: string): string {
        const s = Quickshell.env("SPECTRA_SOCKET");
        return s ? s + "-" + app : Quickshell.env("XDG_RUNTIME_DIR") + "/spectra-" + app + ".sock";
    }
}
