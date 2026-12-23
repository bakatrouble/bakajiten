// Remembered main window state: windowed size and the maximized
// flag are tracked separately. A maximize resizes the window before
// `visibility` flips, so size changes commit only after a short
// settle and a flip to Maximized discards the pending one. The flag
// follows visibility itself because windows are already hidden when
// aboutToQuit fires.
import QtQuick
import QtQuick.Window

QtObject {
    id: state

    // The main ApplicationWindow and the backend with
    // window_state()/save_window_state().
    property var window
    property var backend
    property int windowedWidth: 1100
    property int windowedHeight: 750
    property bool isMaximized: false

    // Apply the stored state (call once from Component.onCompleted).
    function restore() {
        let ws = backend.window_state()
        window.width = ws[0]
        window.height = ws[1]
        windowedWidth = ws[0]
        windowedHeight = ws[1]
        if (ws[2] === 1) {
            isMaximized = true
            window.visibility = Window.Maximized
        }
    }

    readonly property Timer settle: Timer {
        interval: 200
        onTriggered: if (state.window.visibility === Window.Windowed) {
            state.windowedWidth = state.window.width
            state.windowedHeight = state.window.height
        }
    }

    readonly property Connections watch: Connections {
        target: state.window
        function onWidthChanged() {
            state.settle.restart()
        }
        function onHeightChanged() {
            state.settle.restart()
        }
        function onVisibilityChanged(vis) {
            if (vis === Window.Maximized) {
                state.settle.stop()
                state.isMaximized = true
            } else if (vis === Window.Windowed) {
                // Un-maximize returns to the remembered windowed
                // size, not the full-screen one the compositor saw.
                if (state.isMaximized) {
                    state.window.width = state.windowedWidth
                    state.window.height = state.windowedHeight
                }
                state.isMaximized = false
                state.settle.restart()
            }
        }
    }

    // Qt.quit() (File > Quit) bypasses `closing`; aboutToQuit
    // covers every exit path.
    readonly property Connections quit: Connections {
        target: Qt.application
        function onAboutToQuit() {
            state.backend.save_window_state(state.windowedWidth, state.windowedHeight, state.isMaximized)
        }
    }
}
