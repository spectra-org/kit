pragma ComponentBehavior: Bound

import Quickshell
import Quickshell.Hyprland
import QtQuick

// The window of an app that is its own Quickshell process (calendar,
// Passwords; AppLink does the process side): the base of the app's
// singleton. Data only.
// In the shell open/close/toggle and the global spectra:<shortcut> pass on
// to the app (over IPC, starting it when none runs). In the app the window
// is open from the start (openOn = its screen); toggle while it has the
// focus closes it, else it comes here (windowRaise). The singleton keeps
// its own IpcHandler (target ipcTarget; quit() for the app's `quit`).
//   name:       the AppLink name; app: this is the app process
//   shortcut:   the shell's global and IPC target; enabled: it acts
//   openOn:     the screen the window is open on ("" = closed; app only)
//   conf:       the window config: windowMode float | tile | rules,
//               closeMode hide | quit, decorations auto | app | system | none
//               (AppWindow's)
Singleton {
    id: root

    property string name: ""
    property string shortcut: ""
    property string description: ""
    property bool enabled: true
    readonly property bool app: link.inApp
    readonly property string ipcTarget: app ? link.target : shortcut
    property string openOn: ""

    property var conf: ({})
    readonly property string windowMode: ["float", "tile", "rules"].includes(conf.window) ? conf.window : "float"
    readonly property string closeMode: conf.close === "quit" ? "quit" : "hide"
    readonly property string decorations: ["app", "system", "none"].includes(conf.decorations) ? conf.decorations : "auto"

    signal windowRaise
    signal windowToggle

    function focusedScreen(): string {
        return Hyprland.focusedMonitor?.name ?? Quickshell.screens[0]?.name ?? "";
    }

    function open(): void {
        if (!app)
            link.call("open");
        else if (openOn !== "")
            windowRaise();
        else
            openOn = focusedScreen();
    }
    function close(): void {
        if (!app)
            link.call("close");
        else
            openOn = "";
    }
    function toggle(): void {
        if (!app)
            link.call("toggle");
        else if (openOn !== "")
            windowToggle();
        else
            openOn = focusedScreen();
    }
    function quit(): void {
        if (app) {
            console.log(shortcut + ": quit asked; the app ends");
            // Closed first, so the window writes where it was left.
            close();
            Qt.callLater(Qt.quit);
        }
    }

    // The app opens with its window shown.
    Component.onCompleted: {
        if (app)
            openOn = focusedScreen();
    }

    readonly property AppLink link: AppLink {
        name: root.name
    }

    Instantiator {
        model: root.app ? 0 : 1

        GlobalShortcut {
            appid: "spectra"
            name: root.shortcut
            description: root.description
            onPressed: {
                if (root.enabled)
                    root.toggle();
            }
        }
    }
}
