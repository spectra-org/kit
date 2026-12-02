import QtQuick
import "../../../core"
import ".."

// Button: a pill, main action filled in primary, others tonal.
// Built on ButtonBase (state layer, focus ring, keys, accessibility).
// Heights come from Look.control, shared with IconButton of the same size.
//   text:      label (also the accessible name)
//   kind:      "filled" (primary/onPrimary) | "tonal" (secondaryContainer/
//              onSecondaryContainer, like IconButton's "tonal")
//   size:      "sm" | "md" (default) | "lg": height Look.control[size]
//   icon:      leading glyph name ("" = none)
//   hovered, pressed: (read) pointer state
//   clicked(): activated by a left click, a key or an accessibility action
ButtonBase {
    id: root

    property string text: ""
    property string kind: "filled"
    property string size: "md"
    property string icon: ""

    readonly property int _height: Look.control[size] ?? Look.control.md
    // Side padding and label role per size.
    readonly property int _pad: size === "sm" ? Look.space.md : size === "lg" ? Look.space.xl : Look.space.lg
    readonly property string _role: size === "lg" ? "title" : "bodyStrong"

    fill: kind === "tonal" ? Theme.secondaryContainer : Theme.primary
    contentColor: kind === "tonal" ? Theme.onSecondaryContainer : Theme.onPrimary

    implicitWidth: row.implicitWidth + 2 * _pad
    implicitHeight: _height

    Accessible.name: text

    Row {
        id: row
        anchors.centerIn: parent
        spacing: Look.space.sm

        Icon {
            visible: root.icon !== ""
            anchors.verticalCenter: parent.verticalCenter
            name: root.icon
            size: root.size === "sm" ? Look.icon.sm : Look.icon.md
            color: root.contentColor
        }
        Label {
            anchors.verticalCenter: parent.verticalCenter
            role: root._role
            text: root.text
            color: root.contentColor
        }
    }
}
