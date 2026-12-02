import QtQuick

// Shared motion (600 ms, Caelestia's StandardLarge).
NumberAnimation {
    duration: 600
    easing.type: Easing.BezierSpline
    easing.bezierCurve: [0.2, 0, 0, 1, 1, 1]
}
