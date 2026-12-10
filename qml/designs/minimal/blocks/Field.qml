import QtQuick
import "../../../core"
import ".."
import "wordkeys.js" as WordKeys

// Text field: a FieldFrame (tonal pill Look.control.lg high,
// optional leading icon, focus/error ring) holding a TextInput (the typed
// text has no background, role Look.type.input), an optional quiet hint at
// the end (caption, outline) and an optional round submit button while text is typed.
// A FocusScope: forceActiveFocus() on the field focuses the input.
//   text:        the typed text (alias)
//   placeholder: shown while empty
//   icon:        leading glyph name ("" = none)
//   password:    hide the typed text
//   error:       error ring and icon colour
//   ring:        focus ring and accent icon on focus (default true)
//   tabStop:     Tab and Shift+Tab stop here (default true)
//   fill:        the pill's colour (FieldFrame)
//   submitIcon:  glyph of the submit button ("" = none)
//   hint:        quiet text at the end (e.g. a result count; "" = none)
//   focused:     (read) the input has active focus
//   input:       (read) the TextInput, for key handling and selection
//   accepted():  Enter pressed or submit button clicked
//   keyPressed(event): every key press on the input, before the input
//                handles it; set event.accepted to keep it from the input
FocusScope {
    id: root

    property alias text: input.text
    property string placeholder: ""
    property string icon: ""
    property bool password: false
    property bool error: false
    property bool ring: true
    property bool tabStop: true
    property color fill: Theme.surfaceContainerHigh
    property string submitIcon: ""
    property string hint: ""
    readonly property bool focused: input.activeFocus
    readonly property alias input: input

    signal accepted
    signal keyPressed(var event)

    implicitWidth: Look.fieldWidth
    implicitHeight: Look.control.lg

    FieldFrame {
        anchors.fill: parent
        focus: true
        icon: root.icon
        error: root.error
        ring: root.ring
        fill: root.fill
        focused: root.focused

        trailing: [
            // The hint ends space.lg from the edge (space.sm more than the button).
            Item {
                visible: root.hint !== ""
                anchors.verticalCenter: parent.verticalCenter
                width: hintLabel.implicitWidth + Look.space.sm
                height: hintLabel.implicitHeight

                Label {
                    id: hintLabel
                    role: "caption"
                    color: Theme.outline
                    text: root.hint
                }
            },
            IconButton {
                visible: root.submitIcon !== "" && input.text.length > 0
                anchors.verticalCenter: parent.verticalCenter
                size: "sm"
                kind: "filled"
                icon: root.submitIcon
                activeFocusOnTab: false
                onClicked: root.accepted()
            }
        ]

        TextInput {
            id: input
            focus: true
            activeFocusOnTab: root.tabStop
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.verticalCenter: parent.verticalCenter
            clip: true
            color: Theme.onSurface
            selectionColor: Theme.primary
            selectedTextColor: Theme.onPrimary
            font.family: Look.fontFamily
            font.pixelSize: Look.type.input.size
            font.weight: Look.type.input.weight
            font.variableAxes: ({
                    "wght": Look.type.input.weight
                })
            echoMode: root.password ? TextInput.Password : TextInput.Normal
            onAccepted: root.accepted()
            Keys.onPressed: event => {
                root.keyPressed(event);
                if (!event.accepted)
                    WordKeys.handle(input, event);
            }
            // Text set from outside (a form filled from an event) shows its
            // start, not its end, until the field is typed in.
            onTextChanged: if (!activeFocus)
                cursorPosition = 0
            onActiveFocusChanged: if (!activeFocus)
                cursorPosition = 0

            Text {
                anchors.fill: parent
                verticalAlignment: Text.AlignVCenter
                visible: input.text.length === 0 && !input.preeditText
                text: root.placeholder
                textFormat: Text.PlainText
                color: Theme.outline
                font: input.font
                elide: Text.ElideRight
            }
        }
    }
}
