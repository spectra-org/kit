import QtQuick

// Shared motion (200 ms, decelerate): something arriving. The exact time
// mirror of ExitAnim (cubic-bezier(0, 0, 0.7, 1) is (0.3, 0, 1, 1) played
// backwards), so an enter and its exit trace the same path.
NumberAnimation {
    duration: 200
    easing.type: Easing.BezierSpline
    easing.bezierCurve: [0, 0, 0.7, 1, 1, 1]
}
