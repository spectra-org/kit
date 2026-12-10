pragma ComponentBehavior: Bound

import QtQuick
import "../../../core"
import "../blocks"
import ".."

// The frame of a service account's detail (calendar, home): the header
// (Open in browser), the problem banner with its fix, the app's own
// rows (the children: sync, facts …), Test connection with its result,
// then Sign in, Sign out (not for a password file) or Remove (added here)
// while actionsShown (off: the app shows its own, e.g. for an account that
// uses a shared one).
//   account; icon, tertiary, subtitle (the header); webName: the browser
//   button's name, shown with webShown; problem, offline, problemText,
//   fixIcon, fixText (the banner); checking, checkLine (the test);
//   actionsShown (default true): the line and Sign in / Sign out / Remove
//   signals: openWeb, fix, test, signInAgain, signOut, remove
Item {
    id: root

    property var account: null
    readonly property var a: account ?? ({})
    readonly property bool file: a.auth === "file"
    property string icon: "account_circle"
    property bool tertiary: false
    property string subtitle: ""
    property bool webShown: false
    property string webName: ""
    property bool problem: false
    property bool offline: false
    property string problemText: ""
    property string fixIcon: "refresh"
    property string fixText: ""
    property bool checking: false
    property var checkLine: null
    property bool actionsShown: true
    default property alias rows: rowsCol.data

    signal openWeb
    signal fix
    signal test
    signal signInAgain
    signal signOut
    signal remove

    StyledFlickable {
        id: flick
        anchors.fill: parent
        contentHeight: col.height + Look.space.xl
        clip: true

        Column {
            id: col
            width: flick.width
            spacing: Look.space.lg

            AccountDetailHeader {
                width: parent.width
                account: root.a
                icon: root.icon
                tertiary: root.tertiary
                subtitle: root.subtitle

                IconButton {
                    visible: root.webShown
                    kind: "plain"
                    icon: "open_in_new"
                    accessibleName: root.webName
                    onClicked: root.openWeb()
                }
            }

            AccountBanner {
                visible: root.problem
                width: parent.width
                offline: root.offline
                text: root.problemText
                fixIcon: root.fixIcon
                fixText: root.fixText
                onFix: root.fix()
            }

            Column {
                id: rowsCol
                width: parent.width
                spacing: Look.space.lg
            }

            Button {
                kind: "tonal"
                size: "sm"
                icon: "network_check"
                text: "Test connection"
                enabled: !root.checking
                onClicked: root.test()
            }
            AccountCheckResult {
                width: parent.width
                line: root.checkLine
            }

            Rectangle {
                visible: root.actionsShown
                width: parent.width
                height: Look.stroke.hairline
                color: Theme.outlineVariant
            }

            Row {
                visible: root.actionsShown
                spacing: Look.space.sm

                Button {
                    visible: !root.file
                    kind: "tonal"
                    size: "sm"
                    icon: "login"
                    text: root.a.login === "needed" ? "Sign in" : "Sign in again"
                    onClicked: root.signInAgain()
                }
                Button {
                    visible: !root.file && root.a.login !== "needed"
                    kind: "tonal"
                    size: "sm"
                    icon: "logout"
                    text: "Sign out"
                    onClicked: root.signOut()
                }
                Button {
                    visible: root.a.source === "app"
                    kind: "tonal"
                    size: "sm"
                    icon: "delete"
                    text: "Remove"
                    onClicked: root.remove()
                }
            }
        }
    }
}
