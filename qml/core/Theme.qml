pragma Singleton

import Quickshell
import QtQuick

// Colour roles. Values come from ThemeFile (Spectra's theme.json, the same
// values as state.theme), so every app with this kit follows it live;
// without it, from the desktop (DesktopColours, 179). The
// built-in default must stay identical to
// crates/theme-file/schemes/catppuccin-macchiato.json. Data only.
// A wallpaper scheme may be light (`dark` false); a change of colours
// cross-fades every role at once (theme.json `transition`).
Singleton {
    id: root

    // Where the colours come from (179): `auto` (Spectra's theme.json, else
    // the desktop's, else built in), `spectra`, `desktop` or `builtin`; the
    // app's `[theme] source`, as SPECTRA_THEME_SOURCE. The shell sets
    // `spectra`: it is the desktop.
    property string follow: ["spectra", "desktop", "builtin"].includes(Quickshell.env("SPECTRA_THEME_SOURCE")) ? Quickshell.env("SPECTRA_THEME_SOURCE") : "auto"
    readonly property var _data: follow === "auto" || follow === "spectra" ? ThemeFile.data : null
    readonly property bool _wantsDesktop: follow === "desktop" || (follow === "auto" && _data === null)
    // The desktop's colours while they may apply ({colours, mode}; the
    // portal's accent alone also `have: null`), else null.
    readonly property var _desktop: _wantsDesktop ? (desktop.item?.result ?? null) : null
    // The built-in roles the portal's accent is mixed with.
    readonly property var _builtin: ({
            surface: "#24273a",
            onPrimary: "#181926",
            onSurface: "#cad3f5"
        })
    // The scheme, light or dark, and the picture it was made from: they
    // change with the colours (below), not before them.
    property string scheme: "catppuccin-macchiato"
    property string mode: "dark"
    readonly property bool dark: mode !== "light"
    property string source: ""

    // Cross-fade: every role mixes `_from` -> `_to` by `_t`, starting on the
    // first frame of the picture a wallpaper scheme was made from (the
    // wallpaper itself swaps in one frame once decoded).
    readonly property bool _fades: ThemeFile.fake === null && (_data?.transition ?? true)
    property var _from: ({})
    property var _to: ({})
    property real _t: 1
    property bool _started: false
    property string _key: ""
    readonly property var _roles: ["primary", "onPrimary", "primaryContainer", "onPrimaryContainer", "secondary", "onSecondary", "secondaryContainer", "onSecondaryContainer", "tertiary", "onTertiary", "tertiaryContainer", "onTertiaryContainer", "surface", "surfaceContainerLowest", "surfaceContainerLow", "surfaceContainer", "surfaceContainerHigh", "surfaceContainerHighest", "onSurface", "onSurfaceVariant", "outline", "outlineVariant", "error", "onError", "errorContainer", "onErrorContainer", "shadow", "scrim", "red", "peach", "yellow", "green", "teal", "sky", "blue", "mauve", "pink"]
    // Palette roles the live scheme has (`paletteNames`).
    property var _have: null

    // The shell sets this (Design): a wallpaper scheme waits until its
    // picture is on screen (`pictureShown`), at most `pictureWait` ms. Other
    // apps (music) apply at once.
    property bool waitForPictures: false
    readonly property int pictureWait: 400
    property var _shownPictures: []
    property var _pending: null

    function _rgb(v) {
        if (typeof v !== "string")
            return v;
        const n = parseInt(v.slice(1), 16);
        return Qt.rgba(((n >> 16) & 255) / 255, ((n >> 8) & 255) / 255, (n & 255) / 255, 1);
    }
    // Role `k`: the live value (else `fallback`), mixed from the colour shown
    // when the change began while a fade runs.
    function _c(k, fallback) {
        const to = _rgb(_to[k] ?? fallback);
        if (_t >= 1 || _from[k] === undefined)
            return to;
        const a = _from[k];
        return Qt.rgba(a.r + (to.r - a.r) * _t, a.g + (to.g - a.g) * _t, a.b + (to.b - a.b) * _t, 1);
    }
    // SPECTRA_THEME_DEBUG=1: "theme: … at <epoch ms>" lines, the daemon's clock.
    readonly property bool debug: Quickshell.env("SPECTRA_THEME_DEBUG") === "1"
    function log(what: string): void {
        if (debug)
            console.log("theme: " + what + " at " + Date.now());
    }

    // A wallpaper picture is on screen now (WallpaperImage, its first frame),
    // or one screen no longer shows it. Counted: several screens may show one.
    function pictureShown(path: string): void {
        log("picture shown: " + path);
        _shownPictures = _shownPictures.concat([path]);
        if (_pending !== null && _pending.source === path)
            _commit();
    }
    function pictureGone(path: string): void {
        const i = _shownPictures.indexOf(path);
        if (i >= 0)
            _shownPictures = _shownPictures.slice(0, i).concat(_shownPictures.slice(i + 1));
    }

    function _incoming() {
        const desk = _data === null ? _desktop : null;
        const d = _data ?? (desk === null ? null : {
                colours: desk.colours,
                scheme: "desktop",
                mode: desk.mode
            });
        const colours = d?.colours ?? null;
        const next = {
            colours: colours ?? {},
            // The portal's accent alone keeps the built-in palette roles.
            have: desk?.have === null ? null : colours,
            scheme: d?.scheme ?? "catppuccin-macchiato",
            mode: d?.mode ?? "dark",
            source: d?.source ?? ""
        };
        // State pushes rebuild the object every time: only a real change counts.
        const key = JSON.stringify([next.colours, next.scheme, next.mode]);
        if (_started && key === _key && _pending === null)
            return;
        _key = key;
        if (_started && waitForPictures && next.source !== "" && !_shownPictures.includes(next.source)) {
            log("colours wait for " + next.source);
            _pending = next;
            pictureTimer.restart();
            return;
        }
        _pending = next;
        _commit();
    }
    function _commit() {
        const next = _pending;
        _pending = null;
        pictureTimer.stop();
        if (next === null)
            return;
        log("colours start (" + next.scheme + ", " + next.mode + ")");
        if (_started && _fades) {
            const shown = {};
            for (const k of _roles)
                shown[k] = _rgb(root[k]);
            _from = shown;
            _to = next.colours;
            fade.restart();
        } else {
            fade.stop();
            _to = next.colours;
            _t = 1;
        }
        _have = next.have;
        scheme = next.scheme;
        mode = next.mode;
        source = next.source;
        _started = true;
    }
    on_DataChanged: _incoming()
    on_DesktopChanged: _incoming()
    Component.onCompleted: _incoming()

    LazyLoader {
        id: desktop
        active: root._wantsDesktop
        source: Qt.resolvedUrl("DesktopColours.qml")
    }

    Timer {
        id: pictureTimer
        interval: root.pictureWait
        onTriggered: {
            root.log("picture wait over");
            root._commit();
        }
    }

    NumberAnimation {
        id: fade
        target: root
        property: "_t"
        from: 0
        to: 1
        duration: 200
        easing.type: Easing.BezierSpline
        easing.bezierCurve: [0.2, 0, 0, 1, 1, 1]
        onFinished: root.log("colours end")
    }

    readonly property color primary: _c("primary", "#8aadf4")
    property color onPrimary
    readonly property color primaryContainer: _c("primaryContainer", "#424f72")
    property color onPrimaryContainer
    readonly property color secondary: _c("secondary", "#b7bdf8")
    property color onSecondary
    readonly property color secondaryContainer: _c("secondaryContainer", "#414560")
    property color onSecondaryContainer
    readonly property color tertiary: _c("tertiary", "#c6a0f6")
    property color onTertiary
    readonly property color tertiaryContainer: _c("tertiaryContainer", "#554b72")
    property color onTertiaryContainer
    readonly property color surface: _c("surface", _builtin.surface)
    readonly property color surfaceContainerLowest: _c("surfaceContainerLowest", "#181926")
    readonly property color surfaceContainerLow: _c("surfaceContainerLow", "#181926")
    readonly property color surfaceContainer: _c("surfaceContainer", "#1e2030")
    readonly property color surfaceContainerHigh: _c("surfaceContainerHigh", "#363a4f")
    readonly property color surfaceContainerHighest: _c("surfaceContainerHighest", "#494d64")
    property color onSurface
    property color onSurfaceVariant
    readonly property color outline: _c("outline", "#6e738d")
    readonly property color outlineVariant: _c("outlineVariant", "#494d64")
    readonly property color error: _c("error", "#ed8796")
    property color onError
    readonly property color errorContainer: _c("errorContainer", "#604456")
    property color onErrorContainer
    readonly property color shadow: _c("shadow", "#000000")
    readonly property color scrim: _c("scrim", "#000000")

    // Optional palette roles: named hues, for recolouring app icons. A scheme
    // may leave them out; `paletteNames` lists the ones it has (all of them
    // with no daemon: the built-in default has them).
    readonly property var paletteNames: ["red", "peach", "yellow", "green", "teal", "sky", "blue", "mauve", "pink"].filter(n => _have === null || _have[n] !== undefined)
    readonly property color red: _c("red", "#ed8796")
    readonly property color peach: _c("peach", "#f5a97f")
    readonly property color yellow: _c("yellow", "#eed49f")
    readonly property color green: _c("green", "#a6da95")
    readonly property color teal: _c("teal", "#8bd5ca")
    readonly property color sky: _c("sky", "#91d7e3")
    readonly property color blue: _c("blue", "#8aadf4")
    readonly property color mauve: _c("mauve", "#c6a0f6")
    readonly property color pink: _c("pink", "#f5bde6")
    // The hues icons are mapped onto: the palette roles the scheme has, or,
    // with none, its four accents (primary, secondary, tertiary, error).
    readonly property bool fullPalette: paletteNames.length > 0
    readonly property var accents: fullPalette ? paletteNames.map(n => root[n]) : [primary, secondary, tertiary, error]

    // The on* roles: Qt 6.11 reads `onX: …` as a change handler when a
    // property `x` exists (onPrimary -> primary), so a declared initializer
    // never sets the colour (it stays black). Bindings set them instead; do
    // not assign them elsewhere.
    Binding {
        target: root
        property: "onPrimary"
        value: root._c("onPrimary", root._builtin.onPrimary)
    }
    Binding {
        target: root
        property: "onPrimaryContainer"
        value: root._c("onPrimaryContainer", "#cad3f5")
    }
    Binding {
        target: root
        property: "onSecondary"
        value: root._c("onSecondary", "#181926")
    }
    Binding {
        target: root
        property: "onSecondaryContainer"
        value: root._c("onSecondaryContainer", "#cad3f5")
    }
    Binding {
        target: root
        property: "onTertiary"
        value: root._c("onTertiary", "#181926")
    }
    Binding {
        target: root
        property: "onTertiaryContainer"
        value: root._c("onTertiaryContainer", "#cad3f5")
    }
    Binding {
        target: root
        property: "onSurface"
        value: root._c("onSurface", root._builtin.onSurface)
    }
    Binding {
        target: root
        property: "onSurfaceVariant"
        value: root._c("onSurfaceVariant", "#a5adcb")
    }
    Binding {
        target: root
        property: "onError"
        value: root._c("onError", "#181926")
    }
    Binding {
        target: root
        property: "onErrorContainer"
        value: root._c("onErrorContainer", "#f4dbd6")
    }
}
