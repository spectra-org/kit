import QtQuick
import "../../../core"
import ".."

// Icon button: a round (or wider pill) button with one glyph.
// Built on ButtonBase (state layer, focus ring, keys, accessibility).
// Heights come from Look.control, shared with Button of the same size.
//   icon:       glyph name
//   kind:       "filled" (primary/onPrimary) | "tonal" (secondaryContainer/
//               onSecondaryContainer, like Button's "tonal") | "plain" (no
//               fill, onSurfaceVariant)
//   size:       "sm" | "md" (default) | "lg": Look.control[size] square
//   wide:       a wider pill (the main control in a row, e.g. play)
//   contentColor: glyph and state-layer colour (default from kind; override
//               on a tinted container, e.g. onErrorContainer)
//   iconSize:   glyph size (default per size: sm Look.icon.md, else lg)
//   iconFilled: FILL axis (default: on for "filled")
//   accessibleName: name for screen readers (default: the glyph name)
//   width, height: set them to override the size
//   hovered, pressed: (read) pointer state
//   clicked():  activated by a left click, a key or an accessibility action
ButtonBase {
    id: root

    property string icon: ""
    property string kind: "tonal"
    property string size: "md"
    property bool wide: false
    property int iconSize: size === "sm" ? Look.icon.md : Look.icon.lg
    property bool iconFilled: kind === "filled"
    property string accessibleName: icon

    readonly property int _height: Look.control[size] ?? Look.control.md

    fill: kind === "filled" ? Theme.primary : kind === "plain" ? "transparent" : Theme.secondaryContainer
    contentColor: kind === "filled" ? Theme.onPrimary : kind === "plain" ? Theme.onSurfaceVariant : Theme.onSecondaryContainer

    implicitWidth: _height + (wide ? Look.space.md : 0)
    implicitHeight: _height

    Accessible.name: accessibleName

    Icon {
        anchors.centerIn: parent
        name: root.icon
        size: root.iconSize
        filled: root.iconFilled
        color: root.contentColor
    }
}
