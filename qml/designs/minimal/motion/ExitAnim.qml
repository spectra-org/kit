import QtQuick

// Shared motion (200 ms, accelerate; Material 3 standard accelerate, as
// Caelestia's standardAccel): something leaving. EnterAnim is its mirror.
NumberAnimation {
    duration: 200
    easing.type: Easing.BezierSpline
    easing.bezierCurve: [0.3, 0, 1, 1, 1, 1]
}
