import QtQuick
import "../../../core"
import ".."

// A Material Symbols Rounded glyph. Visuals only.
//   name:   glyph name (a ligature, e.g. "search")
//   size:   pixel size (default Look.icon.md; use Look.icon.*)
//   filled: FILL axis 1 instead of 0
//   weight: wght axis (100-700, default Look.iconWeight)
//   color:  glyph colour (default onSurface)
Text {
    id: root

    property string name: ""
    property int size: Look.icon.md
    property bool filled: false
    property int weight: Look.iconWeight

    // Without the icon font Qt would print the glyph name as text: hide it.
    text: Look.iconFamily !== "" ? name : ""
    textFormat: Text.PlainText
    color: Theme.onSurface
    font.family: Look.iconFamily
    font.pixelSize: size
    font.variableAxes: ({
            "FILL": filled ? 1 : 0,
            "wght": weight
        })
    horizontalAlignment: Text.AlignHCenter
    verticalAlignment: Text.AlignVCenter
    width: size
    height: size
}
