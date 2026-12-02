import QtQuick
import "../../../core"
import "../blocks"
import ".."

// Test connection on a server step: nothing is saved; Next waits for a
// passing test of these values (or "Continue without testing"); the
// answer under it.
//   add:      the AccountServiceAdd it belongs to
//   rowShown: the button row (the answer shows while it is for these values)
//   line:     the answer (the service's checkLine)
Column {
    id: test

    required property var add
    property bool rowShown: true
    property var line: null

    spacing: Look.space.md

    Row {
        visible: test.rowShown
        spacing: Look.space.md

        Button {
            kind: "tonal"
            icon: "network_check"
            text: "Test connection"
            enabled: test.add.testable && test.add.check?.step !== "checking"
            onClicked: test.add.runTest(false)
        }
        Label {
            visible: !test.add.passed && !test.add.skipTest
            anchors.verticalCenter: parent.verticalCenter
            role: "bodyStrong"
            color: Theme.primary
            text: "Continue without testing"

            MouseArea {
                anchors.fill: parent
                cursorShape: Qt.PointingHandCursor
                onClicked: test.add.skipTest = true
            }
        }
    }
    AccountCheckResult {
        width: parent.width
        line: test.add.testedKey === test.add.formKey ? test.line : null
    }
}
