import QtQuick
import ".."

// Shared motion (600 ms, Caelestia's StandardLarge; 200 ms with
// Look.reducedMotion).
NumberAnimation {
    duration: Look.reducedMotion ? 200 : 600
    easing.type: Easing.BezierSpline
    easing.bezierCurve: [0.2, 0, 0, 1, 1, 1]
}
