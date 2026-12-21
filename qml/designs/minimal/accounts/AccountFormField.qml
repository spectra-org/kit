import QtQuick
import "../../../core"
import "../blocks"
import ".."

// A labelled form field: the label over the field (the child), an
// optional quiet hint under it, or what is wrong with it. Set the width;
// the field fills it. A problem shows once it was typed in and left, or the form
// asked for all of them (Next), in the error colour in place of the hint,
// and rings the field red.
//   label, hint; the field as the child
//   field:    the Field to ring (its `error`); typed in and left marks it touched
//   problem:  what is wrong ("" : nothing), in plain words
//   showAll:  show the problem even untouched (the form's Next)
//   (read) problemShown
Column {
    id: root

    property string label: ""
    property string hint: ""
    property Item field: null
    property string problem: ""
    property bool showAll: false
    property bool touched: false
    readonly property bool problemShown: problem !== "" && (touched || showAll)
    default property alias content: slot.data

    spacing: Look.space.xs

    Binding {
        when: root.field !== null
        target: root.field
        property: "error"
        value: root.problemShown
    }
    // Typed in, then left (a field only passed through stays quiet).
    property bool edited: false
    Connections {
        target: root.field
        function onTextChanged(): void {
            if (root.field.focused)
                root.edited = true;
        }
        function onFocusedChanged(): void {
            if (!root.field.focused && root.edited)
                root.touched = true;
        }
    }

    Label {
        role: "label"
        color: root.problemShown ? Theme.error : Theme.onSurfaceVariant
        text: root.label
    }
    Item {
        id: slot
        width: root.width
        height: childrenRect.height
    }
    Label {
        visible: root.problemShown || root.hint !== ""
        width: root.width
        role: "caption"
        color: root.problemShown ? Theme.error : Theme.outline
        wrapMode: Text.Wrap
        text: root.problemShown ? root.problem : root.hint
    }
}
