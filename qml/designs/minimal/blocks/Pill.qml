import QtQuick
import ".."

// A fully rounded container: its parts sit centred in a column
// (vertical) or a row (horizontal), with `padding` at both ends. Sizes itself
// to its parts unless given a size.
//   orientation: Qt.Vertical | Qt.Horizontal
//   thickness:   width (vertical) or height (horizontal)
//   padding:     space before the first and after the last part (Look.space.sm)
//   spacing:     gap between parts
//   color:       fill (default Look.surfaceColor("high"))
//   interactive: the whole pill is a button (pointer cursor, role Button;
//                set Accessible.name), emitting clicked() on a left click
//                or an accessibility press
Rectangle {
    id: root

    property int orientation: Qt.Vertical
    property real thickness: Look.barPillWidth
    property real padding: Look.space.sm
    property alias spacing: parts.spacing
    property bool interactive: false
    default property alias content: parts.data

    signal clicked

    readonly property bool _vertical: orientation === Qt.Vertical

    implicitWidth: _vertical ? thickness : parts.implicitWidth + 2 * padding
    implicitHeight: _vertical ? parts.implicitHeight + 2 * padding : thickness
    radius: Look.radiusFull
    color: Look.surfaceColor("high")

    Accessible.role: interactive ? Accessible.Button : Accessible.Grouping
    Accessible.onPressAction: if (interactive)
        root.clicked()

    Grid {
        id: parts
        anchors.centerIn: parent
        columns: root._vertical ? 1 : -1
        rows: root._vertical ? -1 : 1
        horizontalItemAlignment: Grid.AlignHCenter
        verticalItemAlignment: Grid.AlignVCenter
    }

    MouseArea {
        anchors.fill: parent
        enabled: root.interactive
        cursorShape: root.interactive ? Qt.PointingHandCursor : Qt.ArrowCursor
        onClicked: root.clicked()
    }
}
