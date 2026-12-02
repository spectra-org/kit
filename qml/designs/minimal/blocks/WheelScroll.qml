import QtQuick
import ".."

// Wheel scrolling for a Flickable, ListView or GridView. Qt Quick's
// own turns a mouse-wheel notch into a short flick (3 lines of 24 px,
// 15000 px/s² wheel deceleration, capped by maximumFlickVelocity), so a
// fast spin barely adds up (10 notches: ~420 px). This one:
//   - mouse wheel: Look.scroll.step px per notch (hi-res wheels: their
//     share of it), glided over Look.scroll.ms; notches in a quick row
//     add up to their targets and a fast spin grows the step up to
//     Look.scroll.accel times;
//   - touchpad (pixel deltas with scroll phases): follows the fingers 1:1
//     and glides on after they lift (a flick with their speed);
//   - the view's drags and flicks: Look.scroll.maxVelocity and
//     Look.scroll.deceleration.
// Declare it inside the view (it then sits on the content item):
//   WheelScroll { view: list }
// A sideways shelf inside a vertical page: `sideways` (Shift + wheel moves
// it; a plain wheel goes on to the page; touchpad swipes and tilt wheels
// stay with the view itself):
//   WheelScroll { view: shelf; sideways: true }
//   view:     the Flickable it scrolls
//   axis:     "y" (default) or "x": what it moves (sideways: "x")
//   sideways: a shelf in a page, as above
//   scrolled(): the user scrolled with it (a view's movementStarted does
//             not fire for it; e.g. lyrics stop following)
WheelHandler {
    id: root

    property Flickable view: null
    property string axis: sideways ? "x" : "y"
    property bool sideways: false

    signal scrolled

    readonly property bool _x: axis === "x"
    property real _target: 0
    property real _streak: 0
    property real _last: 0
    property real _sign: 0
    property var _samples: []

    enabled: view !== null && view.interactive
    target: null
    orientation: _x && !sideways ? Qt.Horizontal : Qt.Vertical
    acceptedDevices: sideways ? PointerDevice.Mouse : PointerDevice.Mouse | PointerDevice.TouchPad
    acceptedModifiers: sideways ? Qt.ShiftModifier : Qt.KeyboardModifierMask

    function _pos(): real {
        return _x ? view.contentX : view.contentY;
    }
    function _clamp(v: real): real {
        const lo = _x ? view.originX - view.leftMargin : view.originY - view.topMargin;
        const hi = _x ? view.originX + view.contentWidth + view.rightMargin - view.width : view.originY + view.contentHeight + view.bottomMargin - view.height;
        return Math.max(lo, Math.min(Math.max(lo, hi), v));
    }
    function _set(v: real): void {
        if (_x)
            view.contentX = v;
        else
            view.contentY = v;
    }
    // Glides to `by` px from where the last glide was going.
    function scrollBy(by: real): void {
        const from = _pos();
        const to = _clamp((_glide.running ? _target : from) + by);
        if (Math.abs(to - from) < 0.5 && !_glide.running)
            return;
        _target = to;
        _glide.stop();
        _glide.property = _x ? "contentX" : "contentY";
        _glide.from = from;
        _glide.to = to;
        _glide.start();
        scrolled();
    }

    property NumberAnimation _glide: NumberAnimation {
        target: root.view
        duration: Look.scroll.ms
        easing.type: Easing.OutCubic
    }
    property Connections _drag: Connections {
        target: root.view
        function onMovementStarted() {
            root._glide.stop();
        }
    }

    Component.onCompleted: {
        if (!view)
            return;
        view.maximumFlickVelocity = Look.scroll.maxVelocity;
        view.flickDeceleration = Look.scroll.deceleration;
    }

    onWheel: e => {
        const pixel = _x ? e.pixelDelta.x : e.pixelDelta.y;
        const angle = _x ? (e.angleDelta.x !== 0 ? e.angleDelta.x : e.angleDelta.y) : e.angleDelta.y;
        const now = Date.now();
        // Touchpad: 1:1 with the fingers, then a flick at their speed.
        if (e.phase !== Qt.NoScrollPhase) {
            if (e.phase === Qt.ScrollBegin) {
                _glide.stop();
                _samples = [];
            }
            if (pixel !== 0) {
                _glide.stop();
                _set(_clamp(_pos() - pixel));
                _samples = _samples.filter(s => now - s.t < 100).concat([
                    {
                        t: now,
                        d: pixel
                    }
                ]);
                scrolled();
            }
            if (e.phase === Qt.ScrollEnd) {
                const recent = _samples.filter(s => now - s.t < 100);
                _samples = [];
                if (recent.length >= 2) {
                    const span = Math.max(16, now - recent[0].t);
                    const v = recent.reduce((a, s) => a + s.d, 0) / span * 1000;
                    if (Math.abs(v) > 200)
                        view.flick(_x ? v : 0, _x ? 0 : v);
                }
            }
            return;
        }
        if (angle === 0)
            return;
        // Mouse wheel: steps; a quick run of notches grows them.
        _streak = now - _last < 80 && Math.sign(angle) === _sign ? _streak + Math.abs(angle) / 120 : 0;
        _last = now;
        _sign = Math.sign(angle);
        const grow = Math.min(Look.scroll.accel, 1 + Math.max(0, _streak - 1) / 4);
        scrollBy(-angle / 120 * Look.scroll.step * grow);
    }
}
