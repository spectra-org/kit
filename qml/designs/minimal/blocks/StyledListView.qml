import QtQuick

// A ListView with the shared wheel behaviour built in (WheelScroll,
// Look.scroll): use it instead of a bare ListView, so no list scrolls with
// Qt's short wheel flick (spectra-org/shell/crates/spectra/tests/scroll_views.rs checks it).
//   wheel: its WheelScroll (axis, sideways, scrollBy(), scrolled())
ListView {
    id: root

    readonly property alias wheel: wheelScroll

    WheelScroll {
        id: wheelScroll
        view: root
        axis: root.orientation === ListView.Horizontal ? "x" : "y"
    }
}
