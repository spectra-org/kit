import QtQuick
import "../../../core"
import ".."

// The shared base of Button and IconButton: a fully rounded fill,
// a state layer (hover/press tint in the content colour), a primary focus
// ring just outside, the pointer, keys and accessibility. Children (the
// label, the glyph) go on top.
// Keyboard: Tab focuses it, Enter/Return/Space activate.
//   fill:         background colour ("transparent" = none)
//   contentColor: colour of the content and the state layer
//   radius:       corners (default a pill; a tile, e.g. the history's action tiles)
//   hovered, pressed: (read) pointer state
//   clicked():    activated by a left click, a key or an accessibility action
// Set Accessible.name in the derived block.
Item {
    id: root

    property color fill: Theme.primary
    property color contentColor: Theme.onPrimary
    property real radius: Look.radiusFull
    readonly property alias hovered: mouse.containsMouse
    readonly property alias pressed: mouse.pressed

    signal clicked

    opacity: enabled ? 1 : Look.stateLayer.disabled
    activeFocusOnTab: true

    Accessible.role: Accessible.Button
    Accessible.onPressAction: root.clicked()

    Keys.onPressed: e => {
        if (e.key === Qt.Key_Return || e.key === Qt.Key_Enter || e.key === Qt.Key_Space) {
            e.accepted = true;
            root.clicked();
        }
    }

    Rectangle {
        anchors.fill: parent
        radius: root.radius
        color: root.fill
        Behavior on color {
            SmallColorAnim {}
        }
    }

    Rectangle {
        anchors.fill: parent
        radius: root.radius
        color: root.contentColor
        opacity: root.pressed ? Look.stateLayer.press : root.hovered ? Look.stateLayer.hover : 0
        Behavior on opacity {
            SmallAnim {}
        }
    }

    // Keyboard focus ring.
    Rectangle {
        anchors.fill: parent
        anchors.margins: -Look.stroke.ringGap
        radius: root.radius
        color: "transparent"
        border.width: Look.stroke.ring
        border.color: Theme.primary
        opacity: root.activeFocus ? 1 : 0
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
