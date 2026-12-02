import QtQuick
import "../../../core"
import ".."

// Thick slider: a pill track in surfaceContainerHighest, filled in
// the accent from the start (bottom when vertical, left when horizontal).
// The optional icon sits under the track (vertical) or before it
// (horizontal), filled, in the accent.
//   value:        0..1 (clamped, animated)
//   orientation:  Qt.Vertical | Qt.Horizontal
//   thickness:    track width (vertical) or height (horizontal)
//   icon:         glyph name ("" = none)
//   accent:       fill and icon colour (default primary)
//   interactive:  press/drag/wheel on the track
//   iconInteractive: click on the icon (a Look.space.sm larger target, pointer
//                 cursor) emits iconClicked()
//   pressed:      (read) the track is being dragged
//   moved(v):     press or drag on the track, v in 0..1
//   stepped(dir): wheel on the track, dir +1 or -1
//   iconClicked(): click on the icon (e.g. mute toggle)
// While dragging, the dragged value is shown (unsmoothed) instead of
// `value` (which may come back late); it resets on release or cancel.
Item {
    id: root

    property real value: 0
    property int orientation: Qt.Vertical
    property real thickness: Look.osdTrack
    property string icon: ""
    property color accent: Theme.primary
    property bool interactive: false
    property bool iconInteractive: false
    readonly property bool pressed: mouse.pressed

    signal moved(real v)
    signal stepped(int dir)
    signal iconClicked

    readonly property bool _vertical: orientation === Qt.Vertical
    readonly property bool _hasIcon: icon !== ""
    readonly property int _iconSize: Look.icon.md
    property real _drag: -1
    property real _smooth: Math.max(0, Math.min(1, value))
    Behavior on _smooth {
        SmallAnim {}
    }
    readonly property real _shown: _drag >= 0 ? _drag : _smooth

    implicitWidth: _vertical ? Math.max(thickness, _hasIcon ? _iconSize : 0) : Look.sliderLength
    implicitHeight: _vertical ? Look.sliderLength : Math.max(thickness, _hasIcon ? _iconSize : 0)

    Icon {
        id: glyph
        visible: root._hasIcon
        name: root.icon
        size: root._iconSize
        filled: true
        color: root.accent
        x: root._vertical ? (root.width - width) / 2 : 0
        y: root._vertical ? root.height - height : (root.height - height) / 2

        MouseArea {
            anchors.fill: parent
            anchors.margins: -Look.space.sm
            enabled: root.iconInteractive
            cursorShape: Qt.PointingHandCursor
            onClicked: root.iconClicked()
        }
    }

    Rectangle {
        id: track
        readonly property real _gap: root._hasIcon ? Look.space.sm + root._iconSize : 0
        x: root._vertical ? (root.width - width) / 2 : _gap
        y: root._vertical ? 0 : (root.height - height) / 2
        width: root._vertical ? root.thickness : Math.max(0, root.width - _gap)
        height: root._vertical ? Math.max(0, root.height - _gap) : root.thickness
        radius: Math.min(width, height) / 2
        color: Theme.surfaceContainerHighest
        clip: true

        Rectangle {
            readonly property real _len: (root._vertical ? track.height : track.width) * root._shown
            visible: _len > 0
            x: 0
            y: root._vertical ? track.height - _len : 0
            width: root._vertical ? track.width : _len
            height: root._vertical ? _len : track.height
            radius: Math.min(width, height) / 2
            color: root.accent
        }

        MouseArea {
            id: mouse
            anchors.fill: parent
            enabled: root.interactive
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor

            function _at(m): real {
                const v = root._vertical ? 1 - m.y / track.height : m.x / track.width;
                return Math.max(0, Math.min(1, v));
            }
            function _pick(m): void {
                root._drag = _at(m);
                root.moved(root._drag);
            }

            onPressed: m => _pick(m)
            onPositionChanged: m => {
                if (pressed)
                    _pick(m);
            }
            onReleased: root._drag = -1
            onCanceled: root._drag = -1
            onWheel: w => {
                const dir = Math.sign(w.angleDelta.y);
                if (dir !== 0)
                    root.stepped(dir);
            }
        }
    }
}
