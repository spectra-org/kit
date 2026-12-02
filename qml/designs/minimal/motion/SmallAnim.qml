import QtQuick

// Shared motion (200 ms, Caelestia's StandardSmall).
NumberAnimation {
    duration: 200
    easing.type: Easing.BezierSpline
    easing.bezierCurve: [0.2, 0, 0, 1, 1, 1]
}
