// Display-side window reporter: forwards size and visibility events
// to the Rust UiState (which owns the remembered windowed size and
// maximized flag, see window_track.rs) and applies what it asks for.
import QtQuick
import QtQuick.Window

QtObject {
    id: state

    // The main ApplicationWindow, the UiState store and the backend
    // with window_state()/save_window_state() (persistence).
    property var window
    property var ui
    property var backend

    function visCode(v) {
        return v === Window.Windowed ? 0 : v === Window.Maximized ? 1 : 2
    }

    // Apply the stored state (call once from Component.onCompleted).
    function restore() {
        let ws = backend.window_state()
        ui.window_restore(ws[0], ws[1], ws[2] === 1)
        window.width = ws[0]
        window.height = ws[1]
        if (ws[2] === 1)
            window.visibility = Window.Maximized
    }

    readonly property Connections watch: Connections {
        target: state.window
        function onWidthChanged() {
            state.ui.window_resized(state.window.width, state.window.height, state.visCode(state.window.visibility))
        }
        function onHeightChanged() {
            state.ui.window_resized(state.window.width, state.window.height, state.visCode(state.window.visibility))
        }
        function onVisibilityChanged(vis) {
            state.ui.window_visibility(state.visCode(vis))
        }
    }
    readonly property Connections store: Connections {
        target: state.ui
        function onWindow_resize_to(w, h) {
            state.window.width = w
            state.window.height = h
        }
    }

    // Qt.quit() (File > Quit) bypasses `closing`; aboutToQuit
    // covers every exit path.
    readonly property Connections quit: Connections {
        target: Qt.application
        function onAboutToQuit() {
            let s = state.ui.window_commit()
            state.backend.save_window_state(s[0], s[1], s[2] === 1)
        }
    }
}
