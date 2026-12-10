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
            id: skip
            visible: !test.add.passed && !test.add.skipTest
            anchors.verticalCenter: parent.verticalCenter
            role: "bodyStrong"
            color: Theme.primary
            text: "Continue without testing"
            activeFocusOnTab: true
            Accessible.role: Accessible.Link
            Accessible.name: text
            Accessible.onPressAction: test.add.skipTest = true
            Keys.onPressed: e => {
                if (e.key === Qt.Key_Return || e.key === Qt.Key_Enter || e.key === Qt.Key_Space) {
                    e.accepted = true;
                    test.add.skipTest = true;
                }
            }

            // Keyboard focus ring.
            Rectangle {
                anchors.fill: parent
                anchors.margins: -Look.stroke.ringGap
                radius: Look.radiusSmall
                color: "transparent"
                border.width: Look.stroke.ring
                border.color: Theme.primary
                opacity: skip.activeFocus ? 1 : 0
            }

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
