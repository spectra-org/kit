import QtQuick
import "../../../core"
import ".."

// A switch (e.g. the calendars sheet): a pill track Look.switchSize, the
// knob a circle inside it. On: primary track, onPrimary knob at the end;
// off: a hairline outline track, an outline knob at the start. Keyboard:
// Tab focuses it, Space/Enter toggles.
//   checked:   on
//   toggled(): asks to flip it (the owner sets `checked`)
Item {
    id: root

    property bool checked: false
    property string accessibleName: ""

    signal toggled

    implicitWidth: Look.switchSize.w
    implicitHeight: Look.switchSize.h
    activeFocusOnTab: true
    opacity: enabled ? 1 : Look.stateLayer.disabled

    Accessible.role: Accessible.CheckBox
    Accessible.name: accessibleName
    Accessible.checkable: true
    Accessible.checked: checked
    Accessible.onToggleAction: root.toggled()
    Accessible.onPressAction: root.toggled()

    Keys.onPressed: e => {
        if (e.key === Qt.Key_Return || e.key === Qt.Key_Enter || e.key === Qt.Key_Space) {
            e.accepted = true;
            root.toggled();
        }
    }

    Rectangle {
        anchors.fill: parent
        radius: Look.radiusFull
        color: root.checked ? Theme.primary : Theme.surfaceContainerHighest
        border.width: root.checked ? 0 : Look.stroke.hairline
        border.color: Theme.outline
        Behavior on color {
            SmallColorAnim {}
        }
    }

    Rectangle {
        readonly property real d: root.height - 2 * Look.space.xs
        x: root.checked ? root.width - width - Look.space.xs : Look.space.xs
        anchors.verticalCenter: parent.verticalCenter
        width: d
        height: d
        radius: d / 2
        color: root.checked ? Theme.onPrimary : Theme.outline
        Behavior on x {
            SmallAnim {}
        }
        Behavior on color {
            SmallColorAnim {}
        }
    }

    // Keyboard focus ring.
    Rectangle {
        anchors.fill: parent
        anchors.margins: -Look.stroke.ringGap
        radius: Look.radiusFull
        color: "transparent"
        border.width: Look.stroke.ring
        border.color: Theme.primary
        opacity: root.activeFocus ? 1 : 0
    }

    MouseArea {
        anchors.fill: parent
        cursorShape: Qt.PointingHandCursor
        onClicked: root.toggled()
    }
}
