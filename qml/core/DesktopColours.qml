import Quickshell
import Quickshell.Io
import QtQuick
import "desktop-colours.js" as Desktop

// The desktop's colours for Theme while it has no Spectra theme (179).
// KDE: the colour scheme from kdeglobals, watched (the file Plasma's own
// platform theme reads, so it works whatever QT_QPA_PLATFORMTHEME the app
// sets). Elsewhere, or a kdeglobals without colours: the portal's
// color-scheme and accent-color through the app's helper
// (`$SPECTRA_APP_BIN app colours`; Quickshell has no D-Bus of its own).
Scope {
    id: root

    readonly property bool kde: (Quickshell.env("XDG_CURRENT_DESKTOP") || "").split(":").some(d => d.toUpperCase() === "KDE")
    // {colours, mode} from KDE's scheme, or null.
    property var kdeScheme: null
    // {dark, accent} from the portal, or null.
    property var portal: null
    readonly property string helper: Quickshell.env("SPECTRA_APP_BIN") || ""
    // For Theme: KDE's scheme, else the portal's accent over the built-in
    // scheme (`have: null`: its palette roles stay), else null. The
    // built-in scheme has no light variant: a light preference keeps it
    // dark.
    readonly property var result: kdeScheme ?? (portal === null ? null : {
            colours: Desktop.accentColours(portal.accent, Theme._builtin),
            mode: "dark",
            have: null
        })

    FileView {
        path: root.kde ? (Quickshell.env("XDG_CONFIG_HOME") || Quickshell.env("HOME") + "/.config") + "/kdeglobals" : ""
        watchChanges: true
        printErrors: false
        onFileChanged: reload()
        onLoaded: root.kdeScheme = Desktop.kdeColours(Desktop.parseIni(text()))
        onLoadFailed: root.kdeScheme = null
    }

    Process {
        running: root.kdeScheme === null && root.helper !== ""
        command: [root.helper, "app", "colours"]
        stdout: SplitParser {
            onRead: line => root.portal = Desktop.parsePortal(line)
        }
    }
}
