import QtQuick
import ".."

// Shared motion (500 ms, Caelestia's DefaultSpatial; 200 ms with
// Look.reducedMotion).
NumberAnimation {
    duration: Look.reducedMotion ? 200 : 500
    easing.type: Easing.BezierSpline
    easing.bezierCurve: [0.38, 1.21, 0.22, 1, 1, 1]
}
