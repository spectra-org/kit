pragma ComponentBehavior: Bound

import QtQuick
import "../../../core"
import ".."

// A segmented switch (e.g. the wallpaper picker's monitor switch): a tonal
// track Look.control.md high (the field's colour) holding one pill per
// option, Look.control.sm high (concentric: space.xs inside the track); the
// current one filled in primary. Each segment is sized to its icon and label.
//   options:     [{icon, text}] (icon "" = none)
//   current:     index of the filled segment
//   interactive: segments are buttons (pointer cursor), emitting picked(index)
//   equal:       the segments share the given width equally (an icon is
//                left out where it does not fit)
//   chosenWeight: with `equal`, the current segment takes this many shares
//                (e.g. 2.1: it has room for its label, the others for an
//                icon); 1 = all alike
//   track:       the track's colour (default the field's; on a surface of
//                that colour, a lower one)
Item {
    id: root

    property var options: []
    property int current: 0
    property bool interactive: false
    property bool equal: false
    property real chosenWeight: 1
    property color track: Theme.surfaceContainerHigh

    signal picked(int index)

    implicitWidth: segments.implicitWidth + 2 * Look.space.xs
    implicitHeight: Look.control.md

    Accessible.role: Accessible.PageTabList

    Rectangle {
        anchors.fill: parent
        radius: Look.radiusFull
        color: root.track
    }

    Row {
        id: segments
        x: Look.space.xs
        anchors.verticalCenter: parent.verticalCenter
        spacing: Look.space.xs

        Repeater {
            model: root.options

            Item {
                id: segment
                required property var modelData
                required property int index
                readonly property bool chosen: index === root.current
                readonly property color fg: chosen ? Theme.onPrimary : Theme.onSurface

                // One share of the room; the current segment takes chosenWeight of them.
                readonly property real unit: (root.width - 2 * Look.space.xs - (root.options.length - 1) * Look.space.xs) / Math.max(1, root.options.length - 1 + root.chosenWeight)
                readonly property real share: chosen ? unit * root.chosenWeight : unit
                readonly property bool iconFits: !root.equal || segLabel.implicitWidth + Look.icon.sm + Look.space.sm + 2 * Look.space.sm <= share

                implicitWidth: root.equal ? share : content.implicitWidth + 2 * Look.space.md
                implicitHeight: Look.control.sm

                Behavior on implicitWidth {
                    enabled: root.equal && root.chosenWeight !== 1
                    SmallAnim {}
                }

                Accessible.role: Accessible.PageTab
                Accessible.name: modelData.text ?? ""
                Accessible.selected: chosen

                Rectangle {
                    anchors.fill: parent
                    radius: Look.radiusFull
                    color: Theme.primary
                    opacity: segment.chosen ? 1 : 0
                    Behavior on opacity {
                        SmallAnim {}
                    }
                }

                Row {
                    id: content
                    anchors.centerIn: parent
                    spacing: Look.space.sm

                    Icon {
                        visible: name !== "" && segment.iconFits
                        anchors.verticalCenter: parent.verticalCenter
                        name: segment.modelData.icon ?? ""
                        size: Look.icon.sm
                        color: segment.fg
                    }
                    Label {
                        id: segLabel
                        anchors.verticalCenter: parent.verticalCenter
                        role: segment.chosen ? "bodyStrong" : "body"
                        color: segment.fg
                        text: segment.modelData.text ?? ""
                    }
                }

                MouseArea {
                    anchors.fill: parent
                    enabled: root.interactive
                    cursorShape: Qt.PointingHandCursor
                    onClicked: root.picked(segment.index)
                }
            }
        }
    }
}
