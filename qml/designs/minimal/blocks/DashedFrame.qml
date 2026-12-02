import QtQuick
import QtQuick.Shapes
import "../../../core"
import ".."

// A dashed outline with rounded corners (a section's frame while
// editing, "+ Add section"): fills its parent's size, draws no fill.
//   color, radius, line (its width)
Shape {
    id: root

    property color color: Theme.outline
    property real radius: Look.radiusNormal
    property real line: Look.stroke.hairline

    preferredRendererType: Shape.CurveRenderer

    ShapePath {
        strokeColor: root.color
        strokeWidth: root.line
        strokeStyle: ShapePath.DashLine
        dashPattern: [4, 3]
        fillColor: "transparent"

        PathRectangle {
            x: root.line / 2
            y: root.line / 2
            width: root.width - root.line
            height: root.height - root.line
            radius: root.radius
        }
    }
}
