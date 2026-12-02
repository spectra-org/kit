import QtQuick
import "../../../core"
import ".."

// A clickable list row, Look.control.lg high unless sized: a
// secondaryContainer tint when selected (faded, not colour-animated from
// transparent) and a hover layer on the others.
// Children go on top; they should not take the mouse.
//   selected:     the tint (current launcher result, active player)
//   lit:          the hover layer without the pointer (an open submenu row)
//   radius:       corner radius (default Look.radiusNormal)
//   fg, fgVariant: (read) content colours for the current state
//   hovered:      (read) the pointer is over the row
//   clicked():    left click or accessibility press (set Accessible.name)
Item {
    id: root

    property bool selected: false
    property bool lit: false
    property real radius: Look.radiusNormal
    readonly property color fg: selected ? Theme.onSecondaryContainer : Theme.onSurface
    readonly property color fgVariant: selected ? Theme.onSecondaryContainer : Theme.onSurfaceVariant
    readonly property alias hovered: mouse.containsMouse

    signal clicked

    implicitHeight: Look.control.lg

    Accessible.role: Accessible.Button
    Accessible.onPressAction: root.clicked()

    Rectangle {
        anchors.fill: parent
        radius: root.radius
        color: Theme.secondaryContainer
        opacity: root.selected ? 1 : 0
        Behavior on opacity {
            SmallAnim {}
        }
    }
    Rectangle {
        anchors.fill: parent
        radius: root.radius
        color: Theme.onSurface
        opacity: (root.hovered || root.lit) && !root.selected ? Look.stateLayer.hover : 0
        Behavior on opacity {
            SmallAnim {}
        }
    }

    MouseArea {
        id: mouse
        anchors.fill: parent
        hoverEnabled: true
        cursorShape: Qt.PointingHandCursor
        onClicked: root.clicked()
    }
}
