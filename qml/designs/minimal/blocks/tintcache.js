.pragma library

// Icon analyses, shared by every TintIcon: key -> {mean, lo, hi, hue,
// hueY}. Keyed by source URL and the theme's match hues;
// Quickshell gives a changed pixmap a new URL (its change index), so
// entries never go stale. Kept small: cleared when it grows past `limit`.

const limit = 256;
let entries = {};
let count = 0;

function get(key) {
    return entries[key];
}

function put(key, value) {
    if (entries[key] === undefined) {
        if (count >= limit) {
            entries = {};
            count = 0;
        }
        count++;
    }
    entries[key] = value;
    return value;
}
