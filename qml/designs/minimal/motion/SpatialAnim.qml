import QtQuick

// Shared motion (500 ms, Caelestia's DefaultSpatial).
NumberAnimation {
    duration: 500
    easing.type: Easing.BezierSpline
    easing.bezierCurve: [0.38, 1.21, 0.22, 1, 1, 1]
}
