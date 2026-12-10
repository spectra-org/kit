import Quickshell.Io
import QtQuick
import "../../core"

// The shared accounts file, `<state>/spectra/accounts.json` (the Rust kit's
// `spectra_accounts::shared`), read and watched; never written here (the
// owning app's service and a sign-in the user shared write it). No secret
// is in it. A file of a newer version reads as none.
//   accounts:  [{name, kind, url, user, display_name, managed_by, …}]
//   fake:      a list to show instead of the file (gallery pages)
//   first(kind), find(name)
FileView {
    id: root

    property var fake: null
    property var parsed: null
    readonly property var accounts: fake ?? (parsed && (parsed.version ?? 1) <= 1 ? parsed.accounts ?? [] : [])

    function first(kind: string): var {
        return accounts.find(a => a.kind === kind) ?? null;
    }
    function find(name: string): var {
        return accounts.find(a => a.name === name) ?? null;
    }

    path: fake === null ? Paths.stateDir + "/accounts.json" : ""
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
