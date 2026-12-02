import QtQuick
import "../../../core"
import ".."

// The frame of a text field, without an input: one tonal pill
// (the only fill, Look.control.lg high), an optional leading icon, a ring
// in primary on focus or in error on error, a content slot and a trailing
// slot. Field puts its TextInput in the content slot; the lock puts its
// password dots there (no input at all).
//   icon:     leading glyph name ("" = none)
//   focused:  focus ring (primary)
//   error:    error ring and icon colour (wins over focused)
//   ring:     show the focus ring and accent icon (default true; the
//             launcher's always-focused field turns it off)
//   fill:     the pill's colour (default the field's; inside a popover of
//             that colour, a higher one)
//   content:  (default) parts laid in the middle, between lead and trailing;
//             anchor them in their parent (it fills the slot)
//   trailing: parts at the right end (e.g. a submit button); an invisible
//             part takes no room
// A FocusScope, so an input inside with `focus: true` gets the focus when
// the frame (or an enclosing scope) has it; it takes none by itself.
FocusScope {
    id: root

    property string icon: ""
    property bool focused: false
    property bool error: false
    property bool ring: true
    property color fill: Theme.surfaceContainerHigh
    default property alias content: body.data
    property alias trailing: trail.data

    readonly property color _accent: error ? Theme.error : Theme.primary
    // Width of the visible trailing parts (an invisible part takes no room).
    readonly property real _trailWidth: {
        let w = 0;
        for (const c of trail.children)
            if (c.visible)
                w += c.width;
        return w;
    }

    implicitWidth: Look.fieldWidth
    implicitHeight: Look.control.lg

    Rectangle {
        anchors.fill: parent
        radius: Look.radiusFull
        color: root.fill
    }

    // Focus/error ring, faded rather than colour-animated from transparent.
    Rectangle {
        anchors.fill: parent
        radius: Look.radiusFull
        color: "transparent"
        border.width: Look.stroke.ring
        border.color: root._accent
        opacity: ((root.focused && root.ring) || root.error) ? 1 : 0
        Behavior on opacity {
            SmallAnim {}
        }
        Behavior on border.color {
            SmallColorAnim {}
        }
    }

    Icon {
        id: lead
        visible: root.icon !== ""
        anchors.left: parent.left
        anchors.leftMargin: Look.space.lg
        anchors.verticalCenter: parent.verticalCenter
        name: root.icon
        color: (root.error || (root.focused && root.ring)) ? root._accent : Theme.onSurfaceVariant
        Behavior on color {
            SmallColorAnim {}
        }
    }

    Item {
        id: body
        anchors.left: lead.visible ? lead.right : parent.left
        anchors.leftMargin: lead.visible ? Look.space.md : Look.space.lg
        anchors.right: root._trailWidth > 0 ? trail.left : parent.right
        anchors.rightMargin: root._trailWidth > 0 ? Look.space.sm : Look.space.lg
        anchors.top: parent.top
        anchors.bottom: parent.bottom
    }

    Row {
        id: trail
        width: root._trailWidth
        anchors.right: parent.right
        anchors.rightMargin: Look.space.sm
        anchors.verticalCenter: parent.verticalCenter
    }
}
