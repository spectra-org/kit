pragma Singleton

import Quickshell
import QtQuick

// The bundled font files, loaded once: their family names for a design's
// Look to choose from (Look.fontFamily, Look.iconFamily).
Singleton {
    id: root

    readonly property string dir: Quickshell.env("SPECTRA_FONT_DIR") || (Quickshell.shellDir + "/assets/fonts")
    readonly property string rubik: rubikLoader.name
    readonly property string inter: interLoader.name
    readonly property string geist: geistLoader.name
    readonly property string symbols: symbolsLoader.name

    FontLoader {
        id: rubikLoader
        source: "file://" + root.dir + "/Rubik.ttf"
        onStatusChanged: root._check(status, "Rubik.ttf")
    }
    FontLoader {
        id: interLoader
        source: "file://" + root.dir + "/Inter.ttf"
        onStatusChanged: root._check(status, "Inter.ttf")
    }
    FontLoader {
        id: geistLoader
        source: "file://" + root.dir + "/Geist.ttf"
        onStatusChanged: root._check(status, "Geist.ttf")
    }
    FontLoader {
        id: symbolsLoader
        source: "file://" + root.dir + "/MaterialSymbolsRounded.ttf"
        onStatusChanged: root._check(status, "MaterialSymbolsRounded.ttf")
    }

    // One warning per missing file (each loader reports its status once).
    function _check(status: int, file: string): void {
        if (status === FontLoader.Error)
            console.warn("look: font " + file + " not found in " + dir + ", using the system font");
    }
}
