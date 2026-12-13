# QML kit

The QML every Spectra app window shares with the shell (144, 117): the colour roles and the theme file, the minimal design's scale, the building blocks, motion, the app window and the accounts pages, and the fonts. No app logic and no daemon client in it (Look still carries a few per-feature sizes); it is the QML half of the `kit` repo.

## How it works now

- `core/`: `Theme` (colour roles; without Spectra the desktop's, `DesktopColours`, below), `ThemeFile` (reads `$XDG_STATE_HOME/spectra/theme.json`, the contract of `crates/theme-file`), `SessionEnv`, `Fonts` (the bundled font files loaded once; Look picks the theme's family from them), `AppScope` (an app started in its own systemd scope under app.slice, so a restart of the shell's service leaves it running; `openUrl` opens a link through xdg-open that way), `Paths`, `ServiceLink` (a service socket with reconnect).
- `designs/minimal/`: `Look` (the one size/spacing/type scale), `AppWindow`, `SelectionRing`, `CalendarMenu`, `blocks/` (Surface, Button, Field, StyledListView, … and the tint shader), `motion/`, `accounts/` (the accounts page, 106; the shared-account choice and share box, 174; Fill from vault, 173).
- `modules/`: `accounts/` (`accounts.js` the words; `SharedAccounts` the shared accounts file; `VaultFill` the vault link for Fill from vault), `windows/` (AppLink, window memory, the key engine).
- `assets/fonts`: an ignored link the dev shell makes (`nix/fonts.nix`).
- Users link it in at the kit's own paths, so its relative imports (`../../../core`) resolve in their tree: `shell/` links every part (its `core/` and `designs/minimal/` keep their own qmldir for their own files); the apps' `shell/` link the parts they use (listed in their `links.txt`). Quickshell resolves imports by the path in the tree, not the link's target.
- Nix: `.#spectra-qml-kit` ([`shell: nix/package.nix`](https://github.com/spectra-org/shell/blob/master/nix/package.nix)) is the kit as files with shaders built and fonts copied; its `linkIn <dir>` turns a tree's links into the kit into copies from the package. The shell's and the apps' packages use it, so none of them reads `qml` or `shell/` from the source.


## Desktop colours (179)

Theme's order: Spectra's theme.json (or the app's own theme file, `ThemeFile.fallback`) → the desktop's colours → the built-in Catppuccin Macchiato. `SPECTRA_THEME_SOURCE` (an app's `[theme] source`, `spectra-theme-file`'s `ThemeSource`) picks: `auto` (default, that order), `spectra` (never the desktop; the shell's choice, it is the desktop), `desktop` (even while Spectra runs), `builtin`. `SessionEnv` restores it for apps the shell starts. `DesktopColours` is loaded (LazyLoader) only while the desktop may apply, so under Spectra nothing runs and nothing changes.

- **KDE** (`XDG_CURRENT_DESKTOP` has `KDE`): the colour scheme from `$XDG_CONFIG_HOME/kdeglobals`, watched. Read from the file, not Qt's palette: the apps set `QT_QPA_PLATFORMTHEME=gtk3` (icons), and a Nix-built qs may not load the system's Plasma platform plugin; the file has KDE's own roles (Negative, Neutral, Positive, Visited), Qt's palette does not. Mapping (`desktop-colours.js`, `mix(a, b, t)`: `a` moved `t` toward `b`):
  - surfaceContainer = Window; surface and surfaceContainerLowest = View; surfaceContainerLow = mix(View, Window, .5); surfaceContainerHigh = Button; surfaceContainerHighest and outlineVariant = mix(Button, View text, .1)
  - onSurface, on*Container = View text; outline = View ForegroundInactive; onSurfaceVariant = mix(text, inactive, .5)
  - primary and blue = Selection; onPrimary, onSecondary, onTertiary, onError = Selection text; primaryContainer = mix(View, Selection, .3); secondary = ForegroundLink, secondaryContainer = mix(View, Link, .2)
  - error and red = ForegroundNegative, errorContainer = mix(View, Negative, .25); tertiary and mauve = ForegroundVisited, tertiaryContainer = mix(View, Visited, .3); yellow = ForegroundNeutral; green = ForegroundPositive
  - mode: light when View's luminance ≥ .5. A role the scheme lacks keeps the built-in one; a kdeglobals without Window, View or Selection colours (a fresh account) falls to the portal.
- **Elsewhere** (GNOME, KDE without colours): the portal's `org.freedesktop.appearance` `accent-color` through the app's helper, `$SPECTRA_APP_BIN app colours` (`spectra-qsapp`: one JSON line now and per change; Quickshell has no D-Bus). The built-in scheme with primary = accent, primaryContainer = mix(surface, accent, .3), onPrimary light on a dark accent. The built-in scheme has no light variant yet: `color-scheme` light keeps it dark. Without `SPECTRA_APP_BIN` (an app not started through `spectra-qsapp`) only KDE's scheme applies.
- Probe: `nix develop -c tools/desktop-colours-test/run.sh` (offscreen, temp XDG dirs, a fake kdeglobals and a fake helper, no D-Bus).
- For an app's docs ("on another desktop"): `[theme] source = "auto" | "spectra" | "desktop" | "builtin"` in the app's config; on Plasma the app follows the colour scheme with nothing set.


## App windows without Hyprland (179)

`AppWindow` on KDE, GNOME or any desktop without `HYPRLAND_INSTANCE_SIGNATURE`: the desktop places the window (a Wayland app can neither see nor set its position). Nothing is searched or dispatched (`AppToplevel.hyprland` false), so the window maps resizable at once (no fixed-size map: that is Hyprland's float request, and it kept KWin from resizing or maximizing it for the 5 s the search took). With `memory` it opens at the size it was left at and maximized if it was (WindowMemory's `"desktop": {maximized, w, h}`, saved 250 ms after a change and on close; w, h only while not maximized); `focused` is the window's own active state; `raise()` maps it again, so the desktop puts it on the current virtual desktop and output and focuses it. On Hyprland nothing changed: Hyprland and the per-monitor memory place it.
- **Window controls (WC1):** `AppWindow.decorations` (an app's `[window] decorations`, through `AppWindowState.decorations`): `auto` (default) is `app` on a floating desktop and `system` on a tiling one (`HYPRLAND_INSTANCE_SIGNATURE`, or `XDG_CURRENT_DESKTOP` with Hyprland, sway, niri or river); `app`: no desktop title bar (Qt's `FramelessWindowHint` set on the backing window in `windowConnected`, before it first maps: QtWayland then makes no xdg-decoration object, so KWin draws no frame, and no client frame of its own) and the app's own buttons; `system`: the desktop's title bar, the flag never touched (on Hyprland nothing changes); `none`: frameless, no buttons. While frameless the window's outer 4 px (`WindowEdges`, 16 px corners) resize through the desktop (`startSystemResize`) unless maximized, and an app puts two blocks in its header: `WindowControls` (a hairline, minimize, maximize/restore, close; close's layer error on hover; takes no space unless `ownControls`) at its right end and `WindowDragArea` under its controls (a drag: `startSystemMove`, a double click: maximize). Frameless costs KDE's title bar menu (Alt+F3 still opens it) and KWin's shadow and rounded corners.
- Probe: `nix develop -c tools/window-test/run.sh` (offscreen, temp dirs, no D-Bus, no Hyprland; also the decorations per desktop).

## Files

- `core/`, `designs/minimal/`, `modules/`: the QML; [`shell: nix/package.nix`](https://github.com/spectra-org/shell/blob/master/nix/package.nix), `nix/fonts.nix`.
