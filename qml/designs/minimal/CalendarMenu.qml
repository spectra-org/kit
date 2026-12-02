pragma ComponentBehavior: Bound

import QtQuick
import "../../core"
import "blocks"

// A small menu inside the calendar card: the sheet's right-click menu, the
// calendar and repeat pickers. Rows as the tray menus: control.sm high, an icon
// (or a calendar's colour dot) and a label; the checked one in primary. Keys:
// Up/Down move, Enter picks (Esc is the card's).
//   items:  [{key, text, icon, color, checked, danger}] (icon "" and color
//           "" = no lead)
//   picked(key)
Surface {
    id: menu

    property var items: []
    property int current: -1

    // A row's colour dot: a palette role name or "#rrggbb" (kept here so the menu
    // needs no calendar file).
    function dotColor(c: string): color {
        if (!c)
            return Theme.outline;
        if (c.startsWith("#"))
            return c;
        return Theme.paletteNames.includes(c) ? Theme[c] : Theme.primary;
    }

    signal picked(string key)

    width: Look.calendarMenuWidth
    height: col.implicitHeight + 2 * Look.space.xs
    radius: Look.radiusNormal
    floating: true
    level: "high"

    Keys.onUpPressed: current = Math.max(0, current - 1)
    Keys.onDownPressed: current = Math.min(items.length - 1, current + 1)
    Keys.onReturnPressed: {
        if (current >= 0)
            picked(items[current].key);
    }
    Keys.onEnterPressed: {
        if (current >= 0)
            picked(items[current].key);
    }

    // Clicks inside stay inside.
    MouseArea {
        anchors.fill: parent
    }

    Column {
        id: col
        x: Look.space.xs
        y: Look.space.xs
        width: parent.width - 2 * Look.space.xs

        Repeater {
            model: menu.items

            Item {
                id: row
                required property var modelData
                required property int index
                readonly property bool lit: hover.hovered || menu.current === index
                readonly property color fg: modelData.danger ? Theme.error : modelData.checked ? Theme.primary : Theme.onSurface

                width: col.width
                height: Look.control.sm

                Rectangle {
                    anchors.fill: parent
                    radius: Look.menuRowRadius
                    color: row.fg
                    opacity: row.lit ? Look.stateLayer.hover : 0
                }
                Row {
                    x: Look.space.md
                    anchors.verticalCenter: parent.verticalCenter
                    width: parent.width - 2 * Look.space.md
                    spacing: Look.menuGap

                    Item {
                        visible: (row.modelData.icon ?? "") !== "" || (row.modelData.color ?? "") !== ""
                        anchors.verticalCenter: parent.verticalCenter
                        width: Look.menuIconSize
                        height: Look.menuIconSize

                        Icon {
                            visible: (row.modelData.icon ?? "") !== ""
                            anchors.centerIn: parent
                            name: row.modelData.icon ?? ""
                            size: Look.menuIconSize
                            color: row.modelData.danger ? Theme.error : row.modelData.checked ? Theme.primary : Theme.onSurfaceVariant
                        }
                        Rectangle {
                            visible: (row.modelData.icon ?? "") === ""
                            anchors.centerIn: parent
                            width: Look.calendarChipDot
                            height: width
                            radius: width / 2
                            color: menu.dotColor(row.modelData.color ?? "")
                        }
                    }
                    Label {
                        anchors.verticalCenter: parent.verticalCenter
                        width: parent.width - Look.menuIconSize - parent.spacing - (tick.visible ? tick.width + parent.spacing : 0)
                        role: "body"
                        color: row.fg
                        elide: Text.ElideRight
                        text: row.modelData.text
                    }
                    Icon {
                        id: tick
                        visible: row.modelData.checked === true
                        anchors.verticalCenter: parent.verticalCenter
                        name: "check"
                        size: Look.icon.sm
                        color: Theme.primary
                    }
                }
                HoverHandler {
                    id: hover
                }
                MouseArea {
                    anchors.fill: parent
                    cursorShape: Qt.PointingHandCursor
                    onClicked: menu.picked(row.modelData.key)
                }
            }
        }
    }
}
