pragma Singleton

import Quickshell
import QtQuick
import "../../core"

// Minimal design tokens: style (filled, outlined, flat), shapes, surfaces,
// fonts. Style and font come from ThemeFile (theme.json, shared with the apps).
Singleton {
    id: root

    readonly property string style: {
        const s = ThemeFile.data?.style;
        return (s === "outlined" || s === "flat") ? s : "filled";
    }
    readonly property string font: ThemeFile.data?.font ?? "rubik"

    readonly property bool _filled: style === "filled"
    readonly property bool _outlined: style === "outlined"
    readonly property bool _flat: style === "flat"

    // Density (166 DS2, an experiment): "compact" takes the bar, the type,
    // spacing, corners and the launcher one step down the scale for small
    // screens; icons and control heights (tap targets) stay. Set by the
    // shell from its config ("comfortable" by default); apps never set it.
    property string density: "comfortable"
    readonly property bool compact: density === "compact"

    // Calmer motion (shell 166, battery mode): the long animations take
    // the short time. Set by the shell; apps never set it.
    property bool reducedMotion: false

    readonly property int radiusSmall: _flat ? 6 : 12
    readonly property int radiusNormal: _flat || compact ? 12 : 17
    readonly property int radiusLarge: _flat ? 12 : compact ? 17 : 25
    readonly property int radiusFull: 1000
    // Concentric corners: a control inside a surface takes one step less
    // than the surface (radiusLarge -> radiusNormal -> radiusSmall).
    // A pill stays a pill; below radiusSmall stays radiusSmall.
    function radiusInside(outer: int): int {
        if (outer >= radiusFull)
            return radiusFull;
        for (const r of [radiusLarge, radiusNormal, radiusSmall]) {
            if (r < outer)
                return r;
        }
        return radiusSmall;
    }

    // The scale: the only numbers pieces may use.
    // Spacing steps.
    readonly property var space: ({
            xs: 4,
            sm: 8,
            md: 12,
            lg: 16,
            xl: 24,
            xxl: 32
        })
    // Control heights: buttons, icon buttons, fields, chips, list rows.
    readonly property var control: ({
            sm: 32,
            md: 40,
            lg: 48
        })
    // Icon sizes.
    readonly property var icon: ({
            sm: 16,
            md: 20,
            lg: 24,
            xl: 32
        })
    // Type roles: size and weight (Label's `role`). `input` (typed text of a
    // field) and `bodySmall` (supporting text under a name) are outside the plan's list.
    readonly property var type: ({
            caption: {
                size: 11,
                weight: Font.Normal
            },
            label: {
                size: root.compact ? 11 : 12,
                weight: Font.Medium
            },
            bodySmall: {
                size: root.compact ? 11 : 12,
                weight: Font.Normal
            },
            body: {
                size: root.compact ? 12 : 13,
                weight: Font.Normal
            },
            bodyStrong: {
                size: root.compact ? 12 : 13,
                weight: Font.Medium
            },
            input: {
                size: root.compact ? 13 : 15,
                weight: Font.Normal
            },
            title: {
                size: root.compact ? 13 : 15,
                weight: Font.Medium
            },
            headline: {
                size: root.compact ? 15 : 17,
                weight: Font.Medium
            },
            // Synced lyrics lines.
            headlineLarge: {
                size: 24,
                weight: Font.Medium
            },
            // The weather "hero" look's temperature.
            hero: {
                size: 64,
                weight: Font.Light
            },
            display: {
                size: root.compact ? 32 : 40,
                weight: Font.Light
            },
            clock: {
                size: 96,
                weight: Font.Light
            },
            // The split lock's clock.
            clockLarge: {
                size: 176,
                weight: Font.Light
            }
        })
    // Lines: hairline borders and dividers, focus/selection rings, and the
    // gap between a control and its focus ring.
    readonly property var stroke: ({
            hairline: 1,
            ring: 2,
            ringGap: 3
        })
    // State layer opacities (hover, press) and the disabled opacity.
    readonly property var stateLayer: ({
            hover: 0.08,
            press: 0.12,
            disabled: 0.38
        })
    // Scrolling (WheelScroll): px per wheel notch (three list rows), the glide's
    // ms, the most a fast spin multiplies the step by, and flicks: max px/s, deceleration px/s².
    readonly property var scroll: ({
            step: 88,
            ms: 200,
            accel: 1.5,
            maxVelocity: 2600,
            deceleration: 3000
        })
    // Gap between parts (flat: one step tighter) and padding inside cards
    // and panels (filled/outlined space.lg, flat space.md; compact: flat's).
    readonly property int spacing: _flat || compact ? space.sm : space.md
    readonly property int padding: _flat || compact ? space.md : space.lg
    // Block defaults: a field's width, a slider's length, the ring's size
    // and stroke, the Material Symbols weight.
    readonly property int fieldWidth: 280
    readonly property int sliderLength: 160
    readonly property int ringSize: 104
    readonly property int ringThickness: 8
    readonly property int iconWeight: 400
    // A switch's track (the knob is the height less space.xs a side).
    readonly property var switchSize: ({
            w: 40,
            h: 24
        })

    // Bar: width, floating bar and its gap to the screen edges.
    readonly property int barWidth: _filled ? (compact ? 40 : 48) : _outlined ? (compact ? 38 : 46) : (compact ? 36 : 40)
    readonly property bool barFloating: _outlined
    readonly property int barMargin: _outlined ? space.sm : 0
    // A flush bar's concave corners into the screen: how far they reach past
    // its width, and down from the screen edge.
    readonly property int barFillet: Math.min(radiusLarge, barWidth / 2)
    // Bar background level (filled: surfaceContainer, flat: surfaceContainerLowest,
    // outlined: surface).
    readonly property string barLevel: _flat ? "low" : "normal"
    // Space before the first and after the last entry, and between entries.
    readonly property int barPadding: _filled ? space.sm : (_outlined ? space.lg : space.md)
    readonly property int barGap: _outlined ? space.lg : space.md
    // Status symbols (modes, volume, weather chip, tray items): size, fill,
    // colour.
    readonly property int barIconSize: icon.md
    // Tray: space between tray icons in their pill (same density as the popout menu).
    readonly property int barTrayGap: space.md
    // The collapse toggle row, open or closed (closed: a circle): the pill's
    // width minus its space.xs padding at both ends.
    readonly property int barTrayToggleClosed: control.sm - 2 * space.xs
    readonly property bool barIconFilled: _filled
    readonly property color barIconColor: _flat ? Theme.outline : Theme.onSurfaceVariant
    // Tray app icons, bar and menus alike, when tinted.
    readonly property color trayTintColor: barIconColor
    // The speaker symbol's colour (muted stays error).
    readonly property color barStatusColor: _filled ? Theme.primary : barIconColor
    // Audio: the ring look (control.sm across, a ring-width stroke round the
    // symbol), the volume line (as wide as the symbol, 3 high, space.xs under it),
    // the outputs' circles (workspace slots, space.xs apart, in a barPillWidth pill).
    readonly property int barAudioRingSize: barPillWidth
    readonly property int barAudioRingThickness: stroke.ring
    readonly property int barAudioLineWidth: barIconSize
    readonly property int barAudioLineHeight: 3
    readonly property int barAudioSlot: barWsSlot
    // The audio popout: as wide as the widest bar popout.
    readonly property int barAudioMenuWidth: barPopoutMaxWidth - 2 * padding
    // Window symbols in the workspace pill, the tray toggle's glyph.
    readonly property int barSymbolSize: icon.sm
    // Pills in the bar (workspaces, weather chip, tray toggle) are one control.sm
    // wide; a workspace slot inside keeps space.xs at each side (concentric).
    readonly property int barPillWidth: compact ? control.sm - space.xs : control.sm
    readonly property int barSlotWidth: barPillWidth - 2 * space.xs
    // Workspaces (Caelestia's layout): every slot barWsSlot square, barWsGap
    // between slots and as the pill's padding; a slot with windows grows by one
    // barWsRow (a window symbol plus space.xs) per window. Dots: barWsDot for used
    // and active, barWsDotEmpty empty.
    readonly property int barWsSlot: compact ? 24 : 28
    readonly property int barWsGap: space.xs
    readonly property int barWsSymbol: icon.md
    readonly property int barWsRow: barWsSymbol + space.xs
    readonly property int barWsDot: compact ? 8 : 10
    readonly property int barWsDotEmpty: 6
    readonly property string barWsRole: "bodyStrong"
    // Special workspaces: swap's closed hint dots (one per special, as far apart
    // as they are wide), the workspaces under an open swap pill (scaled from the
    // top, faded), the open one's upright name, the inline divider's length.
    readonly property int barWsSpecialDot: space.xs
    readonly property real barWsSwapScale: 0.8
    readonly property real barWsSwapOpacity: 0.4
    readonly property string barWsNameRole: "caption"
    readonly property int barWsDivider: space.lg
    // The active pill's slide: its trailing edge takes this many times the
    // leading edge's SpatialAnim (Caelestia's activeTrail).
    readonly property real barWsTrail: 1.5
    // Clock: type role and the line height of its stacked lines.
    readonly property string barClockRole: "title"
    readonly property real barClockLineHeight: 1.15

    // Bar popouts (same density as the tray): the popout fits its content between
    // these widths (padding Look.padding); menu rows are control.sm with icon.md
    // icons and space.md gaps (menuGap), a row's corners (pills; flat: radiusSmall),
    // the inline submenu's indent (its guide line sits at space.md).
    readonly property int barPopoutMinWidth: 200
    readonly property int barPopoutMaxWidth: 320
    readonly property int menuIconSize: icon.md
    readonly property int menuGap: space.md
    readonly property int menuRowRadius: _flat ? radiusSmall : radiusFull
    readonly property int menuIndent: space.xl

    // Line height of running text (notification bodies).
    readonly property real lineHeight: 1.4

    // Notifications: popup stack (cards plus Look.spacing at each side) and history
    // panel widths, sender picture (and app badge) size, the close button in the
    // header line (smaller than a control so the header stays one text line high),
    // the critical card's quieter header and body.
    readonly property int notifWidth: 360
    readonly property int historyWidth: 420
    readonly property int notifAvatarSize: control.md
    readonly property int notifCloseSize: icon.lg
    readonly property real notifCriticalQuiet: 0.85
    readonly property real notifCriticalBody: 0.9

    // OSD rings: a disc (its box, also without a disc) osdRing across in a column,
    // osdRingRow in a row; the ring sits inside it by osdRingInset (row
    // osdRingInsetRow) with an osdRingThickness stroke and its symbol osdRingIcon (row
    // osdRingIconRow) in the middle. osdRingGap between discs or bare rings.
    readonly property int osdRing: 56
    readonly property int osdRingRow: 44
    readonly property int osdRingInset: space.xs
    readonly property int osdRingInsetRow: stroke.ringGap
    readonly property int osdRingThickness: space.xs
    readonly property int osdRingIcon: 22
    readonly property int osdRingIconRow: 18
    // While a ring's value changes its symbol fades to the percentage, back
    // osdNumberMs after the last change.
    readonly property int osdNumberMs: 1000
    // Hover strip on an edge shared with another monitor: wider, and the OSD shows
    // after the pointer rests this long (crossing is faster).
    readonly property int osdStripShared: 4
    readonly property int osdDwellMs: 300
    readonly property string osdNumberRole: "bodyStrong"
    readonly property string osdNumberRoleRow: "label"
    readonly property int osdRingGap: 10
    // The card (card, sliders): radiusLarge corners (not a pill), osdCardPad
    // padding, osdCardGap between its values.
    readonly property int osdCardRadius: radiusLarge
    readonly property int osdCardPad: space.md
    readonly property int osdCardGap: space.sm
    // Sliders: track width and slider height (icon under it, included) in a column;
    // track height and slider length (icon before it, included) in a row.
    readonly property int osdTrack: space.xl
    readonly property int osdSliderHeight: 208
    readonly property int osdTrackRow: space.lg
    readonly property int osdSliderRowLength: 88
    // Gap to the screen edge (all looks but the drawer).
    readonly property int osdEdge: space.lg
    // The drawer: joined to the edge like the launcher's drawers: outer corners
    // radiusLarge, concave fillets radiusNormal, the bar's surface colour (floating
    // with the bar: Look.barMargin off the edge).
    readonly property int osdDrawerRadius: radiusLarge
    readonly property int osdDrawerFillet: radiusNormal
    // Launcher (Caelestia's): box width, row height, app icon, the most rows shown,
    // the row corners (one step inside the drawer's radiusLarge), the drawer's
    // corners, the heart on favourites, the empty state's height and symbol. The
    // drawers join their edge with fillets of radiusNormal (as the bar popouts).
    readonly property int launcherWidth: compact ? 520 : 600
    readonly property int launcherRowHeight: compact ? control.lg : 56
    readonly property int launcherIconSize: compact ? icon.xl : 36
    readonly property int launcherMaxRows: compact ? 6 : 8
    readonly property int launcherRadius: radiusLarge
    readonly property int launcherRowRadius: radiusInside(radiusLarge)
    readonly property int launcherHeartSize: icon.md
    readonly property int launcherEmptyHeight: 180
    readonly property int launcherEmptyIcon: 40
    // Launcher modes: the countdown bar under a guarded row.
    readonly property int launcherCountdownBar: 3
    // Wallpaper picker: the current picture's size, the scale of the others, the
    // current ring width, the widest the box gets. The daemon's thumbnails are twice
    // the size (spectra-org/shell/crates/wallpaper thumbs::WIDTH, HEIGHT): change both together. The
    // live preview follows the selection once it rests this long (keeps key repeat smooth).
    readonly property int pickerThumbWidth: 320
    readonly property int pickerThumbHeight: 180
    readonly property int pickerPreviewDelay: 150
    readonly property real pickerSideScale: 0.8
    readonly property int pickerRing: 3
    readonly property int pickerMaxWidth: 1400
    // Desktop widgets (media, weather): gap to the screen edge (the window
    // adds shadowRoom around the card; the input region is the card only).
    readonly property int widgetEdge: compact ? space.lg : space.xl
    // A widget this wide or wider takes its wide layout (weather: 12 hours, else 8).
    readonly property int widgetWideAt: 400
    // Docked widgets: the gap between two sections of a dock (a hairline in its
    // middle, inset by the padding), the round corners of a card dock and of a
    // floating (outlined) dock, and how far a dock on the flush bar's edge reaches
    // under the bar (no seam at fractional scales).
    readonly property int dockGap: spacing
    readonly property int dockRadius: radiusLarge
    readonly property int dockOverlap: stroke.ring
    // Separation inside one dock ([dock] separate): the frame round the sections
    // ("spaced", "cards") and the gap between two (also "hairline"), the inner
    // card's corners ("cards").
    readonly property int dockFrame: spacing
    readonly property int dockCardRadius: radiusNormal
    // Media: the widget's cover size, progress track height and its seek area
    // (controls are IconButton md, play wide).
    readonly property int mediaCoverWidget: 76
    readonly property int mediaTrack: 5
    readonly property int mediaSeekHeight: space.lg
    // Volume: the glyph and slider at the end of the controls row, at most this
    // wide (glyph, gap, track), at least this.
    readonly property int mediaVolumeMax: 128
    readonly property int mediaVolumeMin: 64
    // Player switch: "chips" (control.sm, the gap between two), "dots" (a dot, the
    // shown one's length), "below" mini rows (control.md high, a cover of control.sm
    // minus space.xs) and how many rows are reserved, "pill" list rows (control.lg).
    readonly property int mediaChipGap: space.sm
    readonly property int mediaDot: space.sm
    readonly property int mediaDotOn: space.xl
    readonly property int mediaMiniRow: control.md
    readonly property int mediaMiniCover: control.sm - space.xs
    readonly property int mediaOtherRows: 2
    readonly property int mediaListRow: control.lg
    // Music sizes: music/MusicLook.qml.
    // Media looks: "cover"'s cover (wide / narrow) and the art bleed (its strength,
    // blur, where it has faded out as a share of the card), "app"'s cover, "lyrics"'
    // small cover and its three lyric lines' block, the 28 px "tabs" and "bubbles",
    // "header"'s header row, the play button (64 x 48).
    readonly property int mediaCoverHero: 136
    readonly property int mediaCoverHeroSmall: 104
    readonly property real mediaBleed: 0.55
    readonly property real mediaBleedBlur: 1.0
    readonly property real mediaBleedFade: 0.7
    readonly property int mediaCoverApp: 104
    readonly property int mediaCoverAppSmall: 88
    // "bubbles" sit in a pill of the card's colour at this opacity,
    readonly property real mediaBubbleBack: 0.85
    // and step this share of a bubble apart at rest (glyphs stay whole).
    readonly property real mediaBubbleStep: 0.85
    readonly property int mediaCoverSmall: control.lg
    readonly property int mediaLyricBlock: 96
    readonly property int mediaTab: 28
    readonly property int mediaBubble: 28
    readonly property int mediaHeader: 28
    readonly property int mediaPlayWidth: 64
    readonly property int mediaPlayHeight: control.lg
    // The calendar menu (CalendarMenu, also in the music app): its width, a
    // calendar's dot.
    readonly property int calendarMenuWidth: 220
    readonly property int calendarChipDot: space.sm
    // Lock: password pill width (the height is the field's control.lg, the go
    // button an IconButton sm), dot size and the gap between dots. Clock role clock,
    // weather chip control.sm.
    readonly property int lockFieldWidth: 260
    readonly property int lockDot: space.sm
    readonly property int lockDotGap: space.xs
    // Lock motion "blur": how far the column rises into place.
    readonly property int lockRise: 40
    // Lock entry cards: one width for all.
    readonly property int lockCardWidth: 340
    // Split lock: the wide password field on the left, the dashboard drawer's width
    // on the right edge, the left group's inset (a share of the screen width).
    readonly property int lockFieldWidthLarge: 380
    readonly property int lockDashWidth: 480
    readonly property real lockSplitInset: 0.086
    // The dim over the lock background: its opacity.
    readonly property real lockDim: 0.45
    // Game overlay: the panel's width, the game's picture, the frame-time graph's
    // height, the GPU meters, the CPU/RAM sparklines, the clip/mixer slider track;
    // the strip is a control.sm pill.
    readonly property int statsWidth: 380
    readonly property int gameCover: control.lg
    readonly property int gameGraphHeight: 84
    readonly property int gameMeterWidth: 88
    readonly property int gameMeterHeight: 6
    readonly property int gameSparkWidth: 110
    readonly property int gameSparkHeight: 22
    readonly property int gameTrack: 6
    // Graph line width and the fill under it (a tint of the line's colour).
    readonly property real gameLine: 1.5
    readonly property real gameFill: 0.15
    // Share indicator: the chip (a bar pill) and its dot, the pulse (one fade out
    // and back), the tab's height and fillet, the frame line.
    readonly property int sharingChip: barPillWidth
    readonly property int sharingDot: space.sm + stroke.ring
    readonly property int sharingPulse: 2000
    readonly property int sharingTab: control.sm - 2
    readonly property int sharingTabFillet: space.md + 2
    readonly property int sharingFrame: stroke.ringGap
    // Between a shared window's border and its frame (the frame lies on the border).
    readonly property int sharingFrameGap: 0
    // How strongly a shared workspace's slot is tinted ("tint" mark).
    readonly property real sharingTint: 0.3
    readonly property int sharingCardWidth: barPopoutMaxWidth - 2 * padding
    // Privacy card (049 PC2): as wide as the share card; its "In use" pill's
    // peach this strong (the pill itself uses the workspaces' slots and gaps).
    readonly property int privacyCardWidth: sharingCardWidth
    readonly property real privacyStatusTint: 0.22

    readonly property int surfaceBorder: _outlined ? 1 : 0
    readonly property color surfaceBorderColor: Theme.outlineVariant
    // Shadows on floating surfaces: filled and flat (flat: subtle), none
    // when outlined. shadowRoom: the room a window keeps around a floating
    // surface so its shadow never clips (blur + offset; 0 without shadows).
    readonly property bool shadows: !_outlined
    readonly property int shadowBlur: _flat ? 10 : _filled ? 18 : 0
    readonly property int shadowOffset: _flat ? 1 : _filled ? 3 : 0
    readonly property real shadowAlpha: _flat ? 0.25 : 0.4
    readonly property int shadowRoom: shadows ? shadowBlur + shadowOffset : 0

    // level: "low" | "normal" | "high" | "highest"
    function surfaceColor(level: string): color {
        const i = ["low", "normal", "high", "highest"].indexOf(level);
        const n = i < 0 ? 1 : i;
        if (_outlined)
            return [Theme.surface, Theme.surface, Theme.surfaceContainer, Theme.surfaceContainerHigh][n];
        if (_flat)
            return [Theme.surfaceContainerLowest, Theme.surfaceContainerLow, Theme.surfaceContainer, Theme.surfaceContainerHigh][n];
        return [Theme.surfaceContainerLow, Theme.surfaceContainer, Theme.surfaceContainerHigh, Theme.surfaceContainerHighest][n];
    }

    // Text on a colour that is not a theme role (a calendar's): the scheme's dark
    // or light text, whichever reads better on it (WCAG).
    function onColour(c: color): color {
        const darkText = Theme.dark ? Theme.onPrimary : Theme.onSurface;
        const lightText = Theme.dark ? Theme.onSurface : Theme.onPrimary;
        return _contrast(darkText, c) >= _contrast(lightText, c) ? darkText : lightText;
    }
    function _lum(c: color): real {
        const l = v => v <= 0.04045 ? v / 12.92 : Math.pow((v + 0.055) / 1.055, 2.4);
        return 0.2126 * l(c.r) + 0.7152 * l(c.g) + 0.0722 * l(c.b);
    }
    function _contrast(a: color, b: color): real {
        const x = _lum(a), y = _lum(b);
        return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
    }

    readonly property string fontDir: Quickshell.env("SPECTRA_FONT_DIR") || (Quickshell.shellDir + "/assets/fonts")
    readonly property string fontFamily: font === "inter" ? inter.name : font === "geist" ? geist.name : rubik.name
    readonly property string iconFamily: icons.name

    FontLoader {
        id: rubik
        source: "file://" + root.fontDir + "/Rubik.ttf"
        onStatusChanged: root._check(status, "Rubik.ttf")
    }
    FontLoader {
        id: inter
        source: "file://" + root.fontDir + "/Inter.ttf"
        onStatusChanged: root._check(status, "Inter.ttf")
    }
    FontLoader {
        id: geist
        source: "file://" + root.fontDir + "/Geist.ttf"
        onStatusChanged: root._check(status, "Geist.ttf")
    }
    FontLoader {
        id: icons
        source: "file://" + root.fontDir + "/MaterialSymbolsRounded.ttf"
        onStatusChanged: root._check(status, "MaterialSymbolsRounded.ttf")
    }

    // One warning per missing file (each loader reports its status once).
    function _check(status: int, file: string): void {
        if (status === FontLoader.Error)
            console.warn("look: font " + file + " not found in " + fontDir + ", using the system font");
    }
}
