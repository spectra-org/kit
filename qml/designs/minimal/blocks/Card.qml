import QtQuick
import QtQuick.Layouts
import ".."

// A Surface whose parts stack in a column: spacing Look.spacing,
// margins Look.padding. Sizes itself to its parts unless given a size.
//   (Surface props: level, radius, floating, color)
//   spacing: gap between parts
//   padding: margin around the parts (default Look.padding)
Surface {
    id: root

    property real spacing: Look.spacing
    property real padding: Look.padding
    default property alias parts: column.data

    implicitWidth: column.implicitWidth + 2 * padding
    implicitHeight: column.implicitHeight + 2 * padding

    ColumnLayout {
        id: column
        anchors.fill: parent
        anchors.margins: root.padding
        spacing: root.spacing
    }
}
