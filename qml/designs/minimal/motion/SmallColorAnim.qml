import QtQuick

// Shared motion for colours (200 ms, Caelestia's StandardSmall curve).
ColorAnimation {
    duration: 200
    easing.type: Easing.BezierSpline
    easing.bezierCurve: [0.2, 0, 0, 1, 1, 1]
}
