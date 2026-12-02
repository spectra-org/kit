.pragma library

// The keymap engine of Spectra's app windows (music, calendar):
// each app keeps its own table (groups and entries) and passes it here; the
// key handler and the cheat sheet both read the table, so the sheet never
// drifts from what the keys do. Pure functions, no Qt objects: the apps'
// key tests run them (spectra-org/music/tools/music-keys-test, spectra-org/calendar/tools/calendar-keys-test).
//
// A key is a combo string: modifiers in the order ctrl, alt, shift, then
// the key's name ("space", "left", "a", "1", ",", "?"); a chord is two
// combos with a space ("g h"). Symbols are named by the character they
// type, without shift ("?" is Shift+/ on one layout, Shift+ß on another).
//
// An entry: {group, act, arg, keys, text, show}. `act` is what the handler
// runs (with `arg`); an entry without `act` only describes keys handled
// elsewhere, for the sheet. `show` replaces `keys` on the sheet.

// How long a chord's first key waits for the second (ms).
var chordTimeout = 1000;

// --- Combos ------------------------------------------------------------------

// Qt's key codes and modifier bits (stable values of the Qt namespace).
var mod = {shift: 0x02000000, ctrl: 0x04000000, alt: 0x08000000, meta: 0x10000000};
var named = {
    0x20: "space",
    0x01000000: "escape",
    0x01000003: "backspace",
    0x01000004: "enter",
    0x01000005: "enter",
    0x01000007: "delete",
    0x01000012: "left",
    0x01000013: "up",
    0x01000014: "right",
    0x01000015: "down",
    0x01000039: "f10",
    0x01000055: "menu"
};
// Modifier keys alone (Shift, Control, Meta, Alt, AltGr) are no combo.
var modifierKeys = [0x01000020, 0x01000021, 0x01000022, 0x01000023, 0x01001103];

// A key event (Qt key code, its text, Qt modifiers) as a combo; "" for a
// modifier alone, an unknown special key or anything with Super.
function combo(key, text, mods) {
    if (modifierKeys.includes(key) || (mods & mod.meta))
        return "";
    const ctrl = (mods & mod.ctrl) !== 0;
    const alt = (mods & mod.alt) !== 0;
    let shift = (mods & mod.shift) !== 0;
    let name = "";
    if (key === 0x20 || key >= 0x01000000)
        name = named[key] ?? "";
    else if ((key >= 0x41 && key <= 0x5a) || (key >= 0x30 && key <= 0x39))
        name = String.fromCharCode(key).toLowerCase();
    else if (!ctrl && !alt && text && text.length === 1 && text > " ")
        name = text;
    else if (key > 0x20 && key < 0x7f)
        name = String.fromCharCode(key);
    if (name === "")
        return "";
    // A symbol by what it types: the layout's shift is part of it.
    if (name.length === 1 && !/[a-z0-9]/.test(name))
        shift = false;
    return (ctrl ? "ctrl+" : "") + (alt ? "alt+" : "") + (shift ? "shift+" : "") + name;
}

// --- Matching ----------------------------------------------------------------

function find(keymap, c) {
    return keymap.find(e => e.act && e.keys.includes(c)) ?? null;
}

// The first keys of chords.
function prefixes(keymap) {
    const out = [];
    for (const e of keymap)
        for (const k of e.keys)
            if (k.includes(" ") && !out.includes(k.split(" ")[0]))
                out.push(k.split(" ")[0]);
    return out;
}

// Keys that act while a text field has the focus (the field keeps every
// other key): Esc and the Ctrl combos.
function inField(c) {
    return c === "escape" || c.startsWith("ctrl+");
}

var arrows = ["left", "right", "up", "down"];

// One key press. pending: the chord's first key ("" = none); c: the combo;
// ctx: {field: a text field has the focus, grid: a grid has it (it moves
// with the arrows; those that reach here are at its edge and do nothing)}.
// argOf(entry, combo): the entry's argument (default: entry.arg). Returns
// {act, arg, pending, eat}: run act (null: nothing), the next pending key,
// and whether the key is used up.
function step(keymap, pending, c, ctx, argOf) {
    const none = {act: null, arg: undefined, pending: pending, eat: false};
    const arg = (e, k) => argOf ? argOf(e, k) : e.arg;
    if (c === "")
        return none;
    if (pending !== "") {
        const e = find(keymap, pending + " " + c);
        if (e)
            return {act: e.act, arg: arg(e, pending + " " + c), pending: "", eat: true};
        // Anything else ends the chord (Esc too), and is used up.
        return {act: null, arg: undefined, pending: "", eat: true};
    }
    if (ctx?.field && !inField(c))
        return none;
    if (ctx?.grid && arrows.includes(c))
        return {act: null, arg: undefined, pending: "", eat: true};
    if (prefixes(keymap).includes(c))
        return {act: null, arg: undefined, pending: c, eat: true};
    const e = find(keymap, c);
    if (!e)
        return none;
    return {act: e.act, arg: arg(e, c), pending: "", eat: true};
}

// What may follow a chord's first key, for the hint: [{key, text}].
function continuations(keymap, pending) {
    const out = [];
    for (const e of keymap)
        for (const k of e.keys)
            if (k.startsWith(pending + " "))
                out.push({key: cap(k.slice(pending.length + 1)), text: e.text});
    return out;
}

// --- The sheet ---------------------------------------------------------------

var capNames = {
    space: "Space", escape: "Esc", backspace: "Backspace", enter: "Enter", delete: "Delete",
    left: "←", right: "→", up: "↑", down: "↓", f10: "F10", menu: "Menu",
    ctrl: "Ctrl", alt: "Alt", shift: "Shift"
};

// One key's cap text ("ctrl" -> "Ctrl", "g" -> "G", "1…9" stays).
function cap(k) {
    return capNames[k] ?? (k.length === 1 ? k.toUpperCase() : k);
}

// A combo or chord as keycaps: [[step's caps]], e.g. "ctrl+right" ->
// [["Ctrl", "→"]], "g h" -> [["G"], ["H"]], "ctrl++" -> [["Ctrl", "+"]].
function caps(k) {
    return k.split(" ").map(s => {
        const parts = [];
        let rest = s;
        for (const m of ["ctrl+", "alt+", "shift+"])
            if (rest.startsWith(m) && rest.length > m.length) {
                parts.push(cap(m.slice(0, -1)));
                rest = rest.slice(m.length);
            }
        parts.push(cap(rest));
        return parts;
    });
}

// The cheat sheet: [{title, rows: [{keys: [caps(k)], text}]}], in table
// order.
function sheet(groups, keymap) {
    return groups.map(g => ({
                title: g.title,
                rows: keymap.filter(e => e.group === g.id).map(e => ({keys: (e.show ?? e.keys).map(caps), text: e.text}))
            }));
}
