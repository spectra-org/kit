import QtQuick
import "../../core"

// The keyboard selection ring: a primary ring over its parent,
// faded in and out. Set `radius` to the parent's corners.
//   shown: the parent is selected
Rectangle {
    property bool shown: false

    anchors.fill: parent
    color: "transparent"
    border.width: Look.stroke.ring
    border.color: Theme.primary
    opacity: shown ? 1 : 0
    Behavior on opacity {
        SmallAnim {}
    }
}
