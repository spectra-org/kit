.pragma library

// The desktop's colours as Theme roles (179). Pure: kdeglobals' text and the
// portal helper's line in, `#rrggbb` roles out. The formulas are listed in
// qml/README.md ("Desktop colours").

// "r,g,b[,a]" (KConfig) or "#rrggbb" -> [r, g, b], else null.
function rgb(v) {
    if (typeof v !== "string")
        return null;
    const s = v.trim();
    if (/^#[0-9a-fA-F]{6}$/.test(s)) {
        const n = parseInt(s.slice(1), 16);
        return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
    }
    const p = s.split(",").map(x => parseInt(x, 10));
    if (p.length < 3 || p.slice(0, 3).some(x => isNaN(x) || x < 0 || x > 255))
        return null;
    return p.slice(0, 3);
}

function hex(c) {
    return "#" + c.map(x => Math.round(x).toString(16).padStart(2, "0")).join("");
}

// `a` moved `t` (0-1) toward `b`.
function mix(a, b, t) {
    return [0, 1, 2].map(i => a[i] + (b[i] - a[i]) * t);
}

// Relative luminance (sRGB), 0-1.
function luminance(c) {
    const l = c.map(x => {
        const v = x / 255;
        return v <= 0.04045 ? v / 12.92 : Math.pow((v + 0.055) / 1.055, 2.4);
    });
    return 0.2126 * l[0] + 0.7152 * l[1] + 0.0722 * l[2];
}

// An INI text -> {group: {key: value}}; KDE's `[Colors:View]` groups.
function parseIni(text) {
    const out = {};
    let group = null;
    for (const raw of (text ?? "").split("\n")) {
        const line = raw.trim();
        if (line === "" || line.startsWith("#"))
            continue;
        if (line.startsWith("[") && line.endsWith("]")) {
            group = line.slice(1, -1);
            out[group] = out[group] ?? {};
            continue;
        }
        const i = line.indexOf("=");
        if (group !== null && i > 0)
            out[group][line.slice(0, i).trim()] = line.slice(i + 1).trim();
    }
    return out;
}

// KDE's colour scheme (kdeglobals' groups) -> {colours, mode}, or null when
// it lacks the window, view or selection colours (a fresh account: the
// portal's accent applies instead).
function kdeColours(groups) {
    const g = (group, key) => rgb(groups["Colors:" + group]?.[key]);
    const window = g("Window", "BackgroundNormal");
    const view = g("View", "BackgroundNormal");
    const text = g("View", "ForegroundNormal");
    const selection = g("Selection", "BackgroundNormal");
    if (!window || !view || !text || !selection)
        return null;
    const button = g("Button", "BackgroundNormal") ?? window;
    const inactive = g("View", "ForegroundInactive") ?? mix(text, view, 0.4);
    const onSelection = g("Selection", "ForegroundNormal") ?? (luminance(selection) > 0.4 ? view : text);
    const link = g("View", "ForegroundLink") ?? selection;
    const highest = mix(button, text, 0.1);
    const c = {
        surface: view,
        surfaceContainerLowest: view,
        surfaceContainerLow: mix(view, window, 0.5),
        surfaceContainer: window,
        surfaceContainerHigh: button,
        surfaceContainerHighest: highest,
        onSurface: text,
        onSurfaceVariant: mix(text, inactive, 0.5),
        outline: inactive,
        outlineVariant: highest,
        primary: selection,
        onPrimary: onSelection,
        primaryContainer: mix(view, selection, 0.3),
        onPrimaryContainer: text,
        secondary: link,
        onSecondary: onSelection,
        secondaryContainer: mix(view, link, 0.2),
        onSecondaryContainer: text,
        blue: selection
    };
    // The state colours; one the scheme lacks keeps the built-in role.
    const negative = g("View", "ForegroundNegative");
    if (negative)
        Object.assign(c, {
            error: negative,
            onError: onSelection,
            errorContainer: mix(view, negative, 0.25),
            onErrorContainer: text,
            red: negative
        });
    const visited = g("View", "ForegroundVisited");
    if (visited)
        Object.assign(c, {
            tertiary: visited,
            onTertiary: onSelection,
            tertiaryContainer: mix(view, visited, 0.3),
            onTertiaryContainer: text,
            mauve: visited
        });
    const neutral = g("View", "ForegroundNeutral");
    if (neutral)
        c.yellow = neutral;
    const positive = g("View", "ForegroundPositive");
    if (positive)
        c.green = positive;
    const colours = {};
    for (const k in c)
        colours[k] = hex(c[k]);
    return {
        colours: colours,
        mode: luminance(view) < 0.5 ? "dark" : "light"
    };
}

// One line of `<app> app colours` -> {dark, accent}, or null.
function parsePortal(line) {
    try {
        const p = JSON.parse(line);
        return {
            dark: typeof p.dark === "boolean" ? p.dark : null,
            accent: rgb(p.accent) ? p.accent : null
        };
    } catch (e) {
        return null;
    }
}

// The portal's accent over the built-in scheme (`base`: its surface,
// onPrimary and onSurface) -> the roles it changes ({} without an accent).
function accentColours(accent, base) {
    const a = rgb(accent);
    if (!a)
        return {};
    // Text on a dark accent is light.
    const on = luminance(a) > 0.3 ? base.onPrimary : base.onSurface;
    return {
        primary: hex(a),
        onPrimary: on,
        primaryContainer: hex(mix(rgb(base.surface), a, 0.3))
    };
}
