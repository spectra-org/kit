import QtQuick
import "../../../core"
import "../blocks"
import ".."

// A labelled form field: the label over the field (the child), an
// optional quiet hint under it. Set the width; the field fills it.
//   label, hint; the field as the child
Column {
    id: root

    property string label: ""
    property string hint: ""
    default property alias content: slot.data

    spacing: Look.space.xs

    Label {
        role: "label"
        color: Theme.onSurfaceVariant
        text: root.label
    }
    Item {
        id: slot
        width: root.width
        height: childrenRect.height
    }
    Label {
        visible: root.hint !== ""
        width: root.width
        role: "caption"
        color: Theme.outline
        wrapMode: Text.Wrap
        text: root.hint
    }
}
