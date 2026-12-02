import QtQuick
import QtQuick.Shapes
import "../../../core"
import ".."

// A ring: a full track circle and an accent arc from 12 o'clock,
// clockwise, with rounded caps. Children are laid over the ring (e.g. a
// centred value).
//   value:     0..1 (clamped, animated)
//   size:      outer diameter
//   thickness: stroke width
//   accent:    arc colour (default primary)
//   track:     track colour (default surfaceContainerHighest)
Item {
    id: root

    property real value: 0
    property real size: Look.ringSize
    property real thickness: Look.ringThickness
    property color accent: Theme.primary
    property color track: Theme.surfaceContainerHighest

    property real _shown: Math.max(0, Math.min(1, value))
    Behavior on _shown {
        SmallAnim {}
    }

    readonly property real _r: (size - thickness) / 2

    implicitWidth: size
    implicitHeight: size

    Shape {
        anchors.centerIn: parent
        width: root.size
        height: root.size
        preferredRendererType: Shape.CurveRenderer

        ShapePath {
            fillColor: "transparent"
            strokeColor: root.track
            strokeWidth: root.thickness
            capStyle: ShapePath.FlatCap
            PathAngleArc {
                centerX: root.size / 2
                centerY: root.size / 2
                radiusX: root._r
                radiusY: root._r
                startAngle: 0
                sweepAngle: 360
            }
        }
        ShapePath {
            fillColor: "transparent"
            strokeColor: root._shown > 0 ? root.accent : "transparent"
            strokeWidth: root.thickness
            capStyle: ShapePath.RoundCap
            PathAngleArc {
                centerX: root.size / 2
                centerY: root.size / 2
                radiusX: root._r
                radiusY: root._r
                startAngle: -90
                sweepAngle: 360 * root._shown
            }
        }
    }
}
