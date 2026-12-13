import QtQuick
import ".."

// The resize grips of a window without the desktop's frame (179): its
// outer edges and corners hand a resize to the desktop
// (startSystemResize). AppWindow lays it over the content while frameless
// and not maximized.
//   window: the FloatingWindow
Item {
    id: root

    required property var window
    readonly property int grip: Look.space.xs
    readonly property int corner: Look.space.lg

    component Grip: MouseArea {
        required property int edges
        acceptedButtons: Qt.LeftButton
        hoverEnabled: true
        onPressed: root.window.startSystemResize(edges)
    }

    Grip {
        edges: Qt.TopEdge
        cursorShape: Qt.SizeVerCursor
        x: root.corner
        width: root.width - 2 * root.corner
        height: root.grip
    }
    Grip {
        edges: Qt.BottomEdge
        cursorShape: Qt.SizeVerCursor
        x: root.corner
        y: root.height - height
        width: root.width - 2 * root.corner
        height: root.grip
    }
    Grip {
        edges: Qt.LeftEdge
        cursorShape: Qt.SizeHorCursor
        y: root.corner
        width: root.grip
        height: root.height - 2 * root.corner
    }
    Grip {
        edges: Qt.RightEdge
        cursorShape: Qt.SizeHorCursor
        x: root.width - width
        y: root.corner
        width: root.grip
        height: root.height - 2 * root.corner
    }
    Grip {
        edges: Qt.TopEdge | Qt.LeftEdge
        cursorShape: Qt.SizeFDiagCursor
        width: root.corner
        height: root.grip
    }
    Grip {
        edges: Qt.TopEdge | Qt.LeftEdge
        cursorShape: Qt.SizeFDiagCursor
        y: root.grip
        width: root.grip
        height: root.corner - root.grip
    }
    Grip {
        edges: Qt.TopEdge | Qt.RightEdge
        cursorShape: Qt.SizeBDiagCursor
        x: root.width - width
        width: root.corner
        height: root.grip
    }
    Grip {
        edges: Qt.TopEdge | Qt.RightEdge
        cursorShape: Qt.SizeBDiagCursor
        x: root.width - width
        y: root.grip
        width: root.grip
        height: root.corner - root.grip
    }
    Grip {
        edges: Qt.BottomEdge | Qt.LeftEdge
        cursorShape: Qt.SizeBDiagCursor
        y: root.height - height
        width: root.corner
        height: root.grip
    }
    Grip {
        edges: Qt.BottomEdge | Qt.LeftEdge
        cursorShape: Qt.SizeBDiagCursor
        y: root.height - root.corner
        width: root.grip
        height: root.corner - root.grip
    }
    Grip {
        edges: Qt.BottomEdge | Qt.RightEdge
        cursorShape: Qt.SizeFDiagCursor
        x: root.width - width
        y: root.height - height
        width: root.corner
        height: root.grip
    }
    Grip {
        edges: Qt.BottomEdge | Qt.RightEdge
        cursorShape: Qt.SizeFDiagCursor
        x: root.width - width
        y: root.height - root.corner
        width: root.grip
        height: root.corner - root.grip
    }
}
