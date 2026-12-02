pragma ComponentBehavior: Bound

import QtQuick
import "../../../core"
import "../blocks"
import ".."

// An account's facts: key and value rows
// (Server, Sign-in, Holds, From), read-only. A third entry `true` ends the
// value in a lock: the config manages it.
//   facts:    [[key, value], …] or [[key, value, locked], …]
//   keyWidth: the keys' column
Column {
    id: root

    property var facts: []
    property int keyWidth: 96

    spacing: Look.space.sm

    Repeater {
        model: root.facts
        delegate: Item {
            id: kv
            required property var modelData
            readonly property bool locked: modelData[2] === true
            width: root.width
            height: value.implicitHeight

            Label {
                width: root.keyWidth
                role: "body"
                color: Theme.outline
                text: kv.modelData[0]
            }
            Label {
                id: value
                x: root.keyWidth + Look.space.lg
                width: kv.width - x - (kv.locked ? Look.icon.md + Look.space.sm : 0)
                role: "body"
                wrapMode: Text.Wrap
                text: kv.modelData[1]
            }
            Icon {
                visible: kv.locked
                x: value.x + Math.min(value.implicitWidth, value.width) + Look.space.sm
                y: (value.implicitHeight - height) / 2
                name: "lock"
                size: Look.icon.md
                color: Theme.outline
            }
        }
    }
}
