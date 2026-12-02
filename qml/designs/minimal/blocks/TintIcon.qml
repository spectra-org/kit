import QtQuick
import "../../../core"
import "tintcache.js" as TintCache

// An app icon, optionally recoloured to the theme. After Caelestia's ColouredIcon
// and Colouriser (components/effects; GPL-3.0, (c) Caelestia contributors), but
// rasterised at its exact device-pixel size (crisp) and recoloured on the GPU by
// shaders/tint.frag; a hidden Canvas only analyses the icon once.
//   source:  the icon URL
//   size:    pixel size (use Look sizes)
//   tinted:  recolour (false: the icon as sent)
//   colour:  the shade colour (also accent's fallback for grey icons)
//   mode:    "accent" (the icon's dominant hue picks the nearest theme
//            accent; the whole icon in that accent, detail kept) |
//            "primary" (every icon in Theme.primary, detail kept: one
//            colour for the whole tray, follows a wallpaper scheme) |
//            "spread" (as primary, in one of `spread` at its own
//            saturation: the one nearest the icon's main hue, grey icons
//            the primary (spreadBy "hue"), or spread[slot] ("app")) |
//            "shade" (the whole icon in `colour`, detail kept) |
//            "none" (the icon as sent, whatever `tinted` says)
// Analyses are cached per source (tintcache.js).
Item {
    id: root

    property url source
    property int size: 0
    property bool tinted: true
    property color colour
    property string mode: "accent"
    readonly property bool recoloured: tinted && mode !== "none"
    // How much of an accent a tinted icon gets (accent), 0-1: 1 the
    // full accent, lower towards `colour` (the bar's muted icon colour).
    property real strength: 0.6
    // Spread: the colours to pick from, how ("hue" | "app") and the
    // icon's slot ("app"; wraps).
    property var spread: []
    property string spreadBy: "hue"
    property int slot: 0

    implicitWidth: size
    implicitHeight: size
    width: size
    height: size

    // Device pixels across: the icon is rasterised and recoloured at this
    // size, so it maps 1:1 onto the screen.
    readonly property int devicePx: Math.max(1, Math.round(size * Math.max(1, Screen.devicePixelRatio)))
    // 1:1 (whole device pixels, e.g. scale 1): the tint layer is not
    // filtered, so it maps onto the screen as rendered; a half-pixel
    // position snaps instead of blurring. Only a fractional scale filters it.
    readonly property bool exact: Math.abs(size * Math.max(1, Screen.devicePixelRatio) - devicePx) < 0.01
    // A source smaller than the icon (a pixmap that ignores sourceSize, e.g.
    // Nextcloud's 16 px menu icons in a 20 px slot) is shown at a whole multiple of
    // its own size, centred on whole pixels: a fractional stretch blurs it.
    readonly property int nativePx: img.status === Image.Ready ? Math.max(img.implicitWidth, img.implicitHeight) : 0
    readonly property int shownPx: nativePx > 0 && nativePx < devicePx ? nativePx * Math.floor(devicePx / nativePx) : devicePx
    readonly property real shown: shownPx / Math.max(1, Screen.devicePixelRatio)

    Image {
        id: img
        width: root.shown
        height: root.shown
        x: Math.round((root.width - width) / 2)
        y: Math.round((root.height - height) / 2)
        source: root.source
        sourceSize.width: root.devicePx
        sourceSize.height: root.devicePx
        asynchronous: true
        // Always filtered: tray pixmaps (qsimage) ignore sourceSize and come
        // at their own size, so they are scaled here; mipmap keeps a big
        // pixmap shrunk to icon size smooth instead of aliased. A source that
        // honours sourceSize maps 1:1 and is unchanged by filtering.
        smooth: true
        mipmap: true
        // Tinted: hidden until analysed, so the app's colours never flash.
        visible: !root.recoloured || root.analysis !== null

        layer.enabled: root.recoloured
        layer.textureSize: Qt.size(root.shownPx, root.shownPx)
        layer.smooth: !root.exact
        layer.effect: ShaderEffect {
            fragmentShader: Qt.resolvedUrl("shaders/tint.frag.qsb")
            readonly property var u: root.uniforms
            property real centre: u.centre
            property real mean: u.mean
            property real k: u.k
            property real maxL: root.maxL
            property color target: u.target
        }
    }

    // The theme colours: accents by hue (the scheme's palette roles, or
    // its four accents when it has none; Theme.accents). Roles only.
    readonly property var accents: Theme.accents
    readonly property bool fullPalette: Theme.fullPalette
    // With palette roles, hues match by these fixed angles per role name
    // (degrees; app greens around 140-150 are green, not teal) and take the
    // scheme's colour for that role: any scheme's "green" stays green.
    readonly property var roleHues: ({
            red: 0,
            peach: 25,
            yellow: 52,
            green: 130,
            teal: 182,
            sky: 200,
            blue: 222,
            mauve: 275,
            pink: 325
        })
    readonly property var matchList: fullPalette ? Theme.paletteNames.map(n => roleHues[n] / 360) : accents.map(c => Math.max(0, c.hslHue))

    // An accent toned down by `strength`: its hue; saturation moved towards
    // `colour`'s (the bar's muted icons), lightness towards `dim` below the
    // darker of the two, so light parts (a white logo) keep room above it.
    readonly property real dim: 0.15
    // keepSat: the accent's own saturation (spread: the scheme's colour,
    // not a muted one).
    function soften(c: color, keepSat: bool): color {
        const m = (a, b) => a + (b - a) * strength;
        const low = Math.min(colour.hslLightness, c.hslLightness) - dim;
        return Qt.hsla(Math.max(0, c.hslHue), keepSat ? c.hslSaturation : m(colour.hslSaturation, c.hslSaturation), m(low, c.hslLightness), 1);
    }
    // Spread: the colour for an icon whose main hue is `h` (-1: grey).
    function spreadFor(h: real): color {
        if (spread.length === 0)
            return Theme.primary;
        if (spreadBy === "app")
            return spread[Math.abs(slot) % spread.length];
        if (h < 0)
            return Theme.primary;
        // Compared as OKLab hues (as the eye sees them): in HSL a teal-green
        // app (Element) sits nearer cyan than green.
        const want = okHue(Qt.hsla(h, 1, 0.5, 1));
        let best = spread[0];
        for (const c of spread) {
            if (hueDist(want, okHue(c)) < hueDist(want, okHue(best)))
                best = c;
        }
        return best;
    }
    // OKLab hue (Björn Ottosson's matrices), 0-1.
    function okHue(c: color): real {
        const lin = v => v <= 0.04045 ? v / 12.92 : Math.pow((v + 0.055) / 1.055, 2.4);
        const r = lin(c.r), g = lin(c.g), b = lin(c.b);
        const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
        const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
        const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
        const A = 1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s;
        const B = 0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s;
        return ((Math.atan2(B, A) / (2 * Math.PI)) % 1 + 1) % 1;
    }
    // No pixel lighter than the text role: icons never glow over text. On a light
    // scheme the text is dark, so that cap would make every icon black; there icons
    // may use the full range.
    readonly property real maxL: Theme.dark ? Theme.onSurface.hslLightness : 1
    function hueDist(a: real, b: real): real {
        const x = Math.abs(a - b);
        return Math.min(x, 1 - x);
    }
    function nearest(h: real): int {
        let best = 0;
        for (let k = 1; k < matchList.length; k++) {
            if (hueDist(h, matchList[k]) < hueDist(h, matchList[best]))
                best = k;
        }
        return best;
    }

    // Colourful: chroma (max - min) at least this.
    readonly property real chromaMin: 0.1
    // Shade: how much of the icon's own brightness its main colour keeps.
    readonly property real keep: 0.3
    // Accent: how much of the icon's own brightness differences it keeps
    // (1: all; lower: calmer, less glow on light parts).
    readonly property real detail: 0.7

    // The icon's numbers (null until analysed): mean, lo, hi (luma),
    // hue/hueY (dominant colourful hue and its brightness; hue -1: none).
    property var analysis: null

    // Everything the shader needs, from the analysis and the mode.
    readonly property var uniforms: {
        const a = analysis;
        const none = {
            centre: 0,
            mean: 0,
            k: 1,
            target: colour
        };
        if (a === null)
            return none;
        if (mode === "primary" || mode === "spread") {
            // As accent, but always the primary (or the icon's spread colour);
            // a grey icon's mean lands on it.
            const c = mode === "spread" ? soften(spreadFor(a.hue), true) : soften(Theme.primary, false);
            return Object.assign(none, {
                target: c,
                centre: c.hslLightness,
                mean: a.hue >= 0 ? a.hueY : a.mean,
                k: detail
            });
        }
        if (mode === "accent" && a.hue >= 0) {
            // The dominant colour lands on the accent; lighter and darker
            // parts stay so (clamped).
            const c = soften(accents[nearest(a.hue)], false);
            return Object.assign(none, {
                target: c,
                centre: c.hslLightness,
                mean: a.hueY,
                k: detail
            });
        }
        // Shade (and accent for a grey icon): the mean lands near the
        // colour's lightness, the range fitted into 0..1.
        const t = colour.hslLightness;
        let centre = t + keep * (a.mean - t), k = 1;
        if (a.hi - a.lo > 1e-6) {
            k = Math.min(1, maxL / (a.hi - a.lo));
            centre = Math.min(maxL - (a.hi - a.mean) * k, Math.max((a.mean - a.lo) * k, centre));
        }
        return Object.assign(none, {
            centre: centre,
            mean: a.mean,
            k: k
        });
    }

    // Analysis: the icon drawn small on a hidden Canvas and read back.
    Canvas {
        id: probe

        readonly property int n: 48

        width: n
        height: n
        opacity: 0
        enabled: false

        property string loaded: ""
        function load(next: string): void {
            if (next === loaded)
                return;
            if (loaded !== "")
                unloadImage(loaded);
            loaded = next;
            if (next !== "")
                loadImage(next);
        }
        onImageLoaded: requestPaint()
        onAvailableChanged: requestPaint()
        onPaint: {
            const ctx = getContext("2d");
            ctx.reset();
            if (loaded === "" || loaded !== root._key() || !isImageLoaded(loaded))
                return;
            ctx.drawImage(loaded, 0, 0, n, n);
            const result = root.analyse(ctx.getImageData(0, 0, n, n).data);
            TintCache.put(root._key() + "|" + root.matchList.join(","), result);
            root.analysis = result;
        }
    }

    function _key(): string {
        return recoloured ? source.toString() : "";
    }
    function _update(): void {
        const key = _key();
        if (key === "") {
            analysis = null;
            probe.load("");
            return;
        }
        const hit = TintCache.get(key + "|" + matchList.join(","));
        if (hit !== undefined) {
            analysis = hit;
            return;
        }
        analysis = null;
        probe.load(key);
        probe.requestPaint();
    }

    function luma(d: var, i: int): real {
        return (0.299 * d[i] + 0.587 * d[i + 1] + 0.114 * d[i + 2]) / 255;
    }
    function hueOf(r: real, g: real, b: real, mx: real, mn: real): real {
        const c = mx - mn;
        if (c === 0)
            return 0;
        const h = mx === r ? ((g - b) / c) % 6 : mx === g ? (b - r) / c + 2 : (r - g) / c + 4;
        return ((h / 6) % 1 + 1) % 1;
    }
    // Brightness histograms: 32 bins of weight and weighted sum. The
    // dominant brightness is the mean inside the heaviest bin, so a flat
    // region gets its exact value (and so lands exactly on the accent).
    function hist32(): var {
        return {
            w: new Float32Array(32),
            s: new Float32Array(32)
        };
    }
    function addTo(h: var, y: real, a: real): void {
        const j = Math.min(31, Math.floor(y * 32));
        h.w[j] += a;
        h.s[j] += a * y;
    }
    function mode32(h: var): real {
        let top = 0;
        for (let j = 1; j < 32; j++) {
            if (h.w[j] > h.w[top])
                top = j;
        }
        return h.w[top] > 0 ? h.s[top] / h.w[top] : (top + 0.5) / 32;
    }

    function analyse(d: var): var {
        let sum = 0, weight = 0, lo = 1, hi = 0, colourW = 0;
        const hues = new Float32Array(36);
        const px = [];
        for (let i = 0; i < d.length; i += 4) {
            const a = d[i + 3] / 255;
            if (a === 0)
                continue;
            const y = luma(d, i);
            sum += a * y;
            weight += a;
            if (a > 0.5) {
                lo = Math.min(lo, y);
                hi = Math.max(hi, y);
            }
            const r = d[i] / 255, g = d[i + 1] / 255, b = d[i + 2] / 255;
            const mx = Math.max(r, g, b), mn = Math.min(r, g, b);
            if (mx - mn < chromaMin)
                continue;
            const h = hueOf(r, g, b, mx, mn);
            hues[Math.floor(h * 36) % 36] += a * (mx - mn);
            colourW += a;
            px.push([h, y, a]);
        }
        if (weight === 0)
            return {
                mean: 0,
                lo: 0,
                hi: 0,
                hue: -1,
                hueY: 0
            };
        const mean = sum / weight;
        if (hi < lo)
            lo = hi = mean;
        // Dominant hue: the strongest 10-degree bin with its neighbours,
        // when colourful pixels are at least 15 % of the icon.
        let hue = -1, hueY = mean;
        if (colourW >= 0.15 * weight) {
            let top = 0;
            for (let j = 1; j < 36; j++) {
                if (hues[j] > hues[top])
                    top = j;
            }
            const centre = (top + 0.5) / 36;
            let sx = 0, sy = 0;
            const ys = hist32();
            for (const p of px) {
                if (hueDist(p[0], centre) > 1.5 / 36)
                    continue;
                sx += p[2] * Math.cos(2 * Math.PI * p[0]);
                sy += p[2] * Math.sin(2 * Math.PI * p[0]);
                if (p[2] > 0.5)
                    addTo(ys, p[1], p[2]);
            }
            hue = ((Math.atan2(sy, sx) / (2 * Math.PI)) % 1 + 1) % 1;
            hueY = mode32(ys);
        }
        return {
            mean: mean,
            lo: lo,
            hi: hi,
            hue: hue,
            hueY: hueY
        };
    }

    onSourceChanged: _update()
    onRecolouredChanged: _update()
    onMatchListChanged: _update()
    Component.onCompleted: _update()
}
