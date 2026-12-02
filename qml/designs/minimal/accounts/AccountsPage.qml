pragma ComponentBehavior: Bound

import QtQuick
import "../../../core"
import "../blocks"
import ".."

// An app's accounts page: the accounts on
// the left (state in a word, a thin bar while syncing), Add account at the
// list's foot; the selected one's detail, or the add / sign-in steps, on
// the right. It opens on the first account with a problem, else the first.
// Below `narrowAt` the list and the detail are two steps.
//   provider:  the app's accounts module (list, problems, find, stateOf,
//              kindIcon, kindTertiary)
//   detail:    Component for the selected account (use `account`)
//   add:       Component for the add / sign-in steps (use `again`)
//   addHint:   the add row's second line ("Subsonic, Audiobookshelf")
//   backSize:  the narrow back button's size (Look.control key)
//   listWidth, narrowAt
//   (read) current, account; (set) selected, again, opened; pick(name)
Item {
    id: root

    property var provider: null
    property Component detail: null
    property Component add: null
    property string addHint: ""
    property string backSize: "md"
    property int listWidth: 240
    property int narrowAt: 600
    // The account shown, "+" for the add steps, "" for the default.
    property string selected: ""
    // Signing this account in again (its name), else a new one.
    property string again: ""
    // Narrow: the detail is shown (else the list).
    property bool opened: false

    readonly property var list: provider?.list ?? []
    // The names, kept while they stay the same: every
    // state push makes a new list; a model of it would rebuild every row.
    property var names: []
    function keepNames(): void {
        const n = list.map(a => a.name);
        if (n.join("\n") !== names.join("\n"))
            names = n;
    }
    onListChanged: keepNames()
    Component.onCompleted: keepNames()
    readonly property bool narrow: width < narrowAt
    readonly property string current: selected !== "" && (selected === "+" || list.some(a => a.name === selected)) ? selected : list.length === 0 ? "+" : ((provider?.problems ?? [])[0]?.name ?? list[0].name)
    readonly property var account: list.find(a => a.name === current) ?? null

    // The add steps' first field, else the card (for the keys).
    function focusFirst(): void {
        if (pane.visible && paneLoader.item?.focusFirst)
            paneLoader.item.focusFirst();
        else
            card.forceActiveFocus();
    }
    // Narrow: Esc goes from the detail back to the list.
    Keys.onEscapePressed: e => {
        if (narrow && opened)
            opened = false;
        else
            e.accepted = false;
    }
    function pick(name: string): void {
        selected = name;
        again = "";
        opened = true;
    }
    // After the add steps: show `name` (a new account), or the default.
    function finished(name: string): void {
        again = "";
        selected = name;
    }
    function cancelled(): void {
        again = "";
        if (selected === "+")
            selected = "";
        opened = false;
    }

    Surface {
        id: card
        anchors.top: parent.top
        anchors.bottom: parent.bottom
        anchors.bottomMargin: Look.space.md
        width: parent.width
        level: "high"
        radius: Look.radiusNormal
        bordered: false

        Item {
            id: listSide
            visible: !root.narrow || !root.opened
            width: root.narrow ? parent.width : root.listWidth
            height: parent.height

            StyledListView {
                id: listView
                x: Look.space.sm
                y: Look.space.sm
                width: parent.width - 2 * Look.space.sm
                height: parent.height - addRow.height - 3 * Look.space.sm
                clip: true
                spacing: Look.space.xs / 2
                model: root.names

                delegate: AccountRow {
                    required property var modelData
                    width: listView.width
                    provider: root.provider
                    account: root.provider?.find(modelData) ?? null
                    selected: !root.narrow && root.current === modelData
                    onClicked: root.pick(modelData)
                }
            }
            ListRow {
                id: addRow
                x: Look.space.sm
                anchors.bottom: parent.bottom
                anchors.bottomMargin: Look.space.sm
                width: parent.width - 2 * Look.space.sm
                height: Look.control.lg + Look.space.md
                selected: !root.narrow && root.current === "+"
                Accessible.name: "Add account"
                onClicked: root.pick("+")

                Rectangle {
                    id: plus
                    x: Look.space.sm
                    anchors.verticalCenter: parent.verticalCenter
                    width: Look.control.md
                    height: width
                    radius: Look.radiusSmall
                    color: addRow.selected ? Theme.primary : Theme.surfaceContainerHighest

                    Icon {
                        anchors.centerIn: parent
                        name: "add"
                        size: Look.icon.lg
                        color: addRow.selected ? Theme.onPrimary : Theme.onSurfaceVariant
                    }
                }
                Column {
                    anchors.left: plus.right
                    anchors.leftMargin: Look.space.md
                    anchors.verticalCenter: parent.verticalCenter

                    Label {
                        role: "bodyStrong"
                        color: addRow.fg
                        text: "Add account"
                    }
                    Label {
                        visible: text !== ""
                        role: "caption"
                        color: addRow.fgVariant
                        text: root.addHint
                    }
                }
            }
        }
        Rectangle {
            visible: !root.narrow
            x: listSide.width
            width: Look.stroke.hairline
            height: parent.height
            color: Theme.outlineVariant
        }

        // The detail, or the add / sign-in steps.
        Item {
            id: pane
            visible: !root.narrow || root.opened
            x: root.narrow ? 0 : listSide.width + Look.stroke.hairline
            width: parent.width - x
            height: parent.height

            IconButton {
                id: backButton
                visible: root.narrow
                x: Look.space.sm
                y: Look.space.sm
                size: root.backSize
                kind: "plain"
                icon: "arrow_back"
                accessibleName: "Back to the accounts"
                onClicked: root.opened = false
            }
            Loader {
                id: paneLoader
                anchors.fill: parent
                anchors.margins: Look.space.xl
                anchors.topMargin: root.narrow ? backButton.height + Look.space.md : Look.space.xl
                sourceComponent: root.current === "+" || root.again !== "" ? root.add : root.detail
            }
        }
    }
}
