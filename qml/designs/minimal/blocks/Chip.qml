import QtQuick
import "../../../core"
import ".."

// A small pill with an optional icon and a label, Look.control.sm high.
//   text: label ("" = icon only: a circle)
//   icon: leading glyph name ("" = none), filled
//   kind: "tonal" (secondaryContainer) | "outline" (hairline outlineVariant,
//         no fill) | "accent" (primary) | "surface" (a raised surface,
//         onSurface: an unselected filter)
Item {
    id: root

    property string text: ""
    property string icon: ""
    property string kind: "tonal"

    readonly property color _bg: kind === "accent" ? Theme.primary : kind === "outline" ? "transparent" : kind === "surface" ? Look.surfaceColor("high") : Theme.secondaryContainer
    readonly property color _fg: kind === "accent" ? Theme.onPrimary : kind === "outline" ? Theme.onSurfaceVariant : kind === "surface" ? Theme.onSurface : Theme.onSecondaryContainer
    readonly property bool _hasText: text !== ""
    readonly property bool _hasIcon: icon !== ""
    // Start padding: tighter before an icon.
    readonly property int _lead: _hasIcon ? Look.space.sm : Look.space.md

    implicitWidth: _hasText ? row.implicitWidth + _lead + Look.space.md : Look.control.sm
    implicitHeight: Look.control.sm

    Rectangle {
        anchors.fill: parent
        radius: Look.radiusFull
        color: root._bg
        border.width: root.kind === "outline" ? Look.stroke.hairline : 0
        border.color: Theme.outlineVariant
        Behavior on color {
            SmallColorAnim {}
        }
    }

    Row {
        id: row
        anchors.verticalCenter: parent.verticalCenter
        x: root._hasText ? root._lead : (root.width - width) / 2
        spacing: Look.space.xs

        Icon {
            visible: root._hasIcon
            anchors.verticalCenter: parent.verticalCenter
            name: root.icon
            size: Look.icon.sm
            filled: true
            color: root._fg
        }
        Label {
            visible: root._hasText
            anchors.verticalCenter: parent.verticalCenter
            role: "label"
            text: root.text
            color: root._fg
        }
    }
}
