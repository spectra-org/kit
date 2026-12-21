pragma ComponentBehavior: Bound

import QtQuick
import "../../../core"
import "../blocks"
import ".."

// The frame of an add or sign-in-again form: the steps, the title, the
// app's own step content (the children), a busy line, the error, and the
// buttons (Back or Cancel, "Open the browser again", the primary one).
// Keys and focus come from AccountFlow; the app's form handles
// nextPressed() and backPressed().
//   again:        an account to sign in again (null: a new one)
//   step, busy, error; errorField: the field the error belongs to (it shows
//   under that field, not here; "" : here)
//   labels, shownStep, stepsAgain: the AccountSteps row
//   title; busyText, busyShown: the busy line
//   stage, ready: AccountFlow's (Enter runs next only when ready)
//   backText; browserAgain, browserUrl ("Open the page again"); primaryText,
//   primaryEnabled,
//   primaryShown
//   formWidth: the steps' width; flow: chose(advance) after a pick
//   focusFirst(); nextPressed(), backPressed(); cancelled()
Item {
    id: frame

    property var again: null
    property int step: 1
    property bool busy: false
    property string error: ""
    property string errorField: ""
    property var labels: []
    property int shownStep: step
    property bool stepsAgain: again !== null
    property string title: ""
    property string busyText: "Checking with the server…"
    property bool busyShown: busy
    property string stage: String(step)
    property bool ready: !busy
    property string backText: "Cancel"
    property bool browserAgain: false
    property string browserUrl: ""
    property string primaryText: "Next"
    property bool primaryEnabled: ready
    property bool primaryShown: true
    readonly property real formWidth: col.width
    readonly property alias flow: accountFlow
    default property alias content: steps.data

    signal nextPressed
    signal backPressed
    signal cancelled

    function focusFirst(): void {
        accountFlow.focusFirst();
    }

    Keys.onPressed: e => accountFlow.handle(e)
    AccountFlow {
        id: accountFlow
        form: col
        stage: frame.stage
        ready: frame.ready
        onNext: frame.nextPressed()
        onBack: frame.backPressed()
    }

    StyledFlickable {
        id: flick
        anchors.top: parent.top
        anchors.bottom: buttons.top
        anchors.bottomMargin: Look.space.md
        width: parent.width
        contentHeight: col.height
        clip: true

        Column {
            id: col
            width: flick.width
            spacing: Look.space.lg

            AccountSteps {
                labels: frame.labels
                step: frame.shownStep
                again: frame.stepsAgain
            }
            Label {
                width: parent.width
                role: "title"
                wrapMode: Text.Wrap
                text: frame.title
            }
            Column {
                id: steps
                width: parent.width
                spacing: Look.space.lg
            }
            Label {
                visible: frame.busyShown
                role: "body"
                color: Theme.primary
                text: frame.busyText
            }
            Label {
                visible: frame.error !== "" && frame.errorField === ""
                width: parent.width
                role: "body"
                wrapMode: Text.Wrap
                color: Theme.error
                text: frame.error
            }
        }
    }

    Row {
        id: buttons
        anchors.right: parent.right
        anchors.bottom: parent.bottom
        spacing: Look.space.sm

        Button {
            kind: "tonal"
            text: frame.backText
            onClicked: frame.backPressed()
        }
        Button {
            visible: frame.browserAgain
            kind: "tonal"
            text: "Open the page again"
            onClicked: AppScope.openUrl(frame.browserUrl)
        }
        Button {
            visible: frame.primaryShown
            enabled: frame.primaryEnabled
            text: frame.primaryText
            onClicked: frame.nextPressed()
        }
    }
}
