pragma ComponentBehavior: Bound

import QtQuick
import "../../../core"
import "../blocks"
import ".."

// Where the add steps are: a numbered dot and a
// word per step, the current one in primary, the done ones tinted. Signing
// in again shows its one step, always current.
//   labels: the steps' words; step: the current (1-based); again
Row {
    id: root

    property var labels: []
    property int step: 1
    property bool again: false

    spacing: Look.space.sm

    Repeater {
        model: root.labels

        Row {
            id: stepItem
            required property string modelData
            required property int index
            readonly property bool on: root.again || root.step === index + 1
            spacing: Look.space.xs

            Rectangle {
                width: Look.icon.lg
                height: width
                radius: width / 2
                color: stepItem.on ? Theme.primary : root.step > stepItem.index + 1 ? Theme.primaryContainer : Theme.surfaceContainerHigh

                Label {
                    anchors.centerIn: parent
                    role: "caption"
                    color: stepItem.on ? Theme.onPrimary : Theme.onSurfaceVariant
                    text: stepItem.index + 1
                }
            }
            Label {
                anchors.verticalCenter: parent.verticalCenter
                role: "bodyStrong"
                color: stepItem.on ? Theme.onSurface : Theme.outline
                text: stepItem.modelData
            }
        }
    }
}
