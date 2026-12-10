pragma ComponentBehavior: Bound

import QtQuick
import "../../../core"
import "../blocks"
import ".."

// An app's choice when a shared account of its kind exists (174 NA2): "Use
// your Nextcloud account" (preselected) or "Sign in separately" (the app's
// own login, a full path: nothing needs the shared account). Hidden while
// there is none. Set the width.
//   shared:      the shared account (SharedAccounts.first(kind)), or null
//   appName:     "Calendar"; serviceName: "Nextcloud"
//   useShared:   the choice; chose(useShared) on a press
Column {
    id: root

    property var shared: null
    property string appName: "this app"
    property string serviceName: "Nextcloud"
    property bool useShared: shared !== null
    readonly property string who: {
        const s = shared;
        if (!s)
            return "";
        const host = (s.url ?? "").replace(/^[a-z]+:\/\//, "").replace(/[/?#].*$/, "");
        return (s.display_name || s.user || "") + (host ? " on " + host : "");
    }

    signal chose(bool useShared)

    visible: shared !== null
    spacing: Look.space.sm

    component Choice: ListRow {
        id: choice

        property string title: ""
        property string body: ""
        property bool picked: false

        width: root.width
        height: texts.implicitHeight + 2 * Look.space.md
        radius: Look.radiusNormal
        tabStop: true
        Accessible.role: Accessible.RadioButton
        Accessible.name: title
        Accessible.checkable: true
        Accessible.checked: picked

        Rectangle {
            anchors.fill: parent
            radius: choice.radius
            color: "transparent"
            border.width: Look.stroke.ring
            border.color: choice.picked ? Theme.primary : Theme.outlineVariant
        }
        Rectangle {
            id: dot
            x: Look.space.md
            y: Look.space.md
            width: Look.icon.md
            height: width
            radius: width / 2
            color: "transparent"
            border.width: Look.stroke.ring
            border.color: choice.picked ? Theme.primary : Theme.outline

            Rectangle {
                anchors.centerIn: parent
                visible: choice.picked
                width: parent.width / 2
                height: width
                radius: width / 2
                color: Theme.primary
            }
        }
        Column {
            id: texts
            anchors.left: dot.right
            anchors.leftMargin: Look.space.md
            anchors.right: parent.right
            anchors.rightMargin: Look.space.md
            y: Look.space.md
            spacing: Look.space.xs / 2

            Label {
                role: "bodyStrong"
                color: choice.fg
                text: choice.title
            }
            Label {
                width: parent.width
                role: "bodySmall"
                color: choice.fgVariant
                wrapMode: Text.Wrap
                text: choice.body
            }
        }
    }

    Choice {
        title: "Use your " + root.serviceName + " account"
        body: root.who + ", already signed in. " + root.appName + " uses the same sign-in; signing out there signs " + root.appName + " out too."
        picked: root.useShared
        onClicked: {
            root.useShared = true;
            root.chose(true);
        }
    }
    Choice {
        title: "Sign in separately"
        body: "A login just for " + root.appName + ": another server or user, or keep " + root.appName + " apart from the rest. Its own sign-in."
        picked: !root.useShared
        onClicked: {
            root.useShared = false;
            root.chose(false);
        }
    }
}
