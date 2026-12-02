import QtQuick

// Shared motion (200 ms, Caelestia's DefaultEffects).
NumberAnimation {
    duration: 200
    easing.type: Easing.BezierSpline
    easing.bezierCurve: [0.34, 0.8, 0.34, 1, 1, 1]
}
