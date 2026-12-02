import QtQuick
import "../../../core"
import ".."

// Text on the type scale: plain text in the Look font,
// size and weight from the role, onSurface unless coloured.
//   role:    "caption" | "label" | "bodySmall" | "body" | "bodyStrong" | "input" | "title"
//            | "headline" | "headlineLarge" | "display" | "clock" (Look.type;
//            unknown = body)
//   tabular: fixed-width digits (times, numbers that change)
//   paragraph: running text: lines Look.lineHeight times the size apart
//            (as CSS line-height; wraps need wrapMode)
//   (Text props: text, color, elide, wrapMode, ...)
Text {
    property string role: "body"
    property bool tabular: false
    property bool paragraph: false

    readonly property var _type: Look.type[role] ?? Look.type.body

    textFormat: Text.PlainText
    color: Theme.onSurface
    font.family: Look.fontFamily
    font.pixelSize: _type.size
    font.weight: _type.weight
    // The fonts are variable: the weight must be set on the wght axis too
    // (Qt applies font.weight alone only as a synthetic bold).
    font.variableAxes: ({
            "wght": _type.weight
        })
    font.features: tabular ? ({
            "tnum": 1
        }) : ({})
    lineHeightMode: paragraph ? Text.FixedHeight : Text.ProportionalHeight
    lineHeight: paragraph ? Math.round(_type.size * Look.lineHeight) : 1
}
