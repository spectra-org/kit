import QtQuick
import "../../../core"
import "../blocks"
import ".."

// A connection test's answer: one tinted row, green with
// what answered ("Navidrome 0.55.2 · OpenSubsonic · 42 ms"), yellow with a
// note, red with the problem and a hint; a quiet line while testing.
//   line: {tone: "ok"|"warn"|"error"|"busy", text, hint} (Accounts.checkLine;
//         null: nothing shown)
Rectangle {
    id: root

    property var line: null

    readonly property string tone: line?.tone ?? ""

    visible: line !== null
    height: visible ? col.implicitHeight + 2 * Look.space.md : 0
    radius: Look.radiusSmall
    color: tone === "error" ? Theme.errorContainer : tone === "busy" ? "transparent" : Theme.surfaceContainerHighest

    Icon {
        id: glyph
        x: Look.space.md
        y: Look.space.md
        name: root.tone === "ok" ? "check_circle" : root.tone === "warn" ? "info" : root.tone === "busy" ? "hourglass_top" : "error"
        size: Look.icon.lg
        color: root.tone === "ok" ? Theme.green : root.tone === "warn" ? Theme.yellow : root.tone === "busy" ? Theme.primary : Theme.onErrorContainer
    }
    Column {
        id: col
        anchors.left: glyph.right
        anchors.leftMargin: Look.space.md
        anchors.right: parent.right
        anchors.rightMargin: Look.space.md
        y: Look.space.md
        spacing: Look.space.xs / 2

        Label {
            width: parent.width
            role: "bodyStrong"
            wrapMode: Text.Wrap
            color: root.tone === "error" ? Theme.onErrorContainer : Theme.onSurface
            text: root.line?.text ?? ""
        }
        Label {
            visible: text !== ""
            width: parent.width
            role: "bodySmall"
            wrapMode: Text.Wrap
            color: root.tone === "error" ? Theme.onErrorContainer : Theme.onSurfaceVariant
            text: root.line?.hint ?? ""
        }
    }
}
