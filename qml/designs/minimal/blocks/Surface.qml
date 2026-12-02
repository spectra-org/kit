import QtQuick
import QtQuick.Effects
import "../../../core"
import ".."

// A themed background: fill, border and shadow follow the Look tokens.
// Children go on top of the fill (default property).
//   level:    "low" | "normal" | "high" | "highest" (Look.surfaceColor)
//   radius:   corner radius
//   floating: a floating surface gets a shadow when the style has shadows
//   color:    fill (default from level; override for tinted surfaces)
//   bordered: draws the style's border (false: e.g. a section inside a dock)
Item {
    id: root

    property string level: "normal"
    property real radius: Look.radiusNormal
    property bool floating: false
    property color color: Look.surfaceColor(level)
    property bool bordered: true

    default property alias content: body.data

    // Cheap analytic shadow (no offscreen layer). A window keeps
    // Look.shadowRoom around a floating surface so it never clips.
    RectangularShadow {
        anchors.fill: fill
        visible: Look.shadows && root.floating
        radius: root.radius
        blur: Look.shadowBlur
        offset.y: Look.shadowOffset
        color: Qt.alpha(Theme.shadow, Look.shadowAlpha)
        cached: true
    }

    Rectangle {
        id: fill
        anchors.fill: parent
        radius: root.radius
        color: root.color
        border.width: root.bordered ? Look.surfaceBorder : 0
        border.color: Look.surfaceBorderColor
    }

    Item {
        id: body
        anchors.fill: parent
    }
}
