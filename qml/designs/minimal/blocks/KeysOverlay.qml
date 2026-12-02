pragma ComponentBehavior: Bound

import QtQuick
import "../../../core"
import ".."

// An app's keys (`?`) over a scrim: a sheet generated from its keymap, a
// column per group, keycaps and what they do. A click outside closes it
// (Esc is the window's). Fill the window and bind `visible`.
//   groups: the keymap's sheet() ([{title, rows: [{keys, text}]}])
//   closed()
MouseArea {
    id: overlay

    property var groups: []

    signal closed

    // A row's keys as one list of keycaps (each a step's parts).
    function capsOf(keys: var): var {
        const out = [];
        for (let i = 0; i < keys.length; i++)
            for (let j = 0; j < keys[i].length; j++)
                out.push(keys[i][j]);
        return out;
    }

    onClicked: closed()

    Rectangle {
        anchors.fill: parent
        color: Theme.scrim
        opacity: 0.5
    }

    Surface {
        anchors.centerIn: parent
        implicitWidth: cols.implicitWidth + 2 * Look.space.xl
        implicitHeight: head.height + cols.implicitHeight + 3 * Look.space.xl
        radius: Look.radiusLarge
        floating: true
        level: "high"

        MouseArea {
            anchors.fill: parent
        }

        Label {
            id: head
            x: Look.space.xl
            y: Look.space.xl
            role: "headline"
            text: "Keys"
        }

        Row {
            id: cols
            x: Look.space.xl
            anchors.top: head.bottom
            anchors.topMargin: Look.space.xl
            spacing: Look.space.xxl

            Repeater {
                model: overlay.groups

                Column {
                    id: group
                    required property var modelData
                    spacing: Look.space.sm

                    Label {
                        role: "label"
                        color: Theme.onSurfaceVariant
                        font.capitalization: Font.AllUppercase
                        text: group.modelData.title
                    }
                    Repeater {
                        model: group.modelData.rows

                        Row {
                            id: line
                            required property var modelData
                            spacing: Look.space.md

                            Row {
                                width: 128
                                spacing: Look.space.xs

                                Repeater {
                                    model: overlay.capsOf(line.modelData.keys)

                                    Rectangle {
                                        id: keycap
                                        required property var modelData
                                        width: Math.max(Look.control.sm - Look.space.sm, capText.implicitWidth + Look.space.md)
                                        height: Look.control.sm - Look.space.sm
                                        radius: Look.radiusSmall / 2
                                        color: Look.surfaceColor("highest")

                                        Label {
                                            id: capText
                                            anchors.centerIn: parent
                                            role: "caption"
                                            text: keycap.modelData.join("+")
                                        }
                                    }
                                }
                            }
                            Label {
                                anchors.verticalCenter: parent.verticalCenter
                                role: "bodySmall"
                                text: line.modelData.text
                            }
                        }
                    }
                }
            }
        }
    }
}
