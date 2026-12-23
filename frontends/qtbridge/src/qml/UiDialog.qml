// Display-side adapter between a Popup and the Rust `UiState`.
// The popup never opens or closes itself: it follows the store's
// `dialog_changed` signal with explicit open()/close() (a `visible:`
// binding on a Popup.Window re-shows the dialog right after Close),
// auto-close is disabled, and Esc / a popup-side close are turned
// into `close_dialog` requests.
import QtQuick
import QtQuick.Controls

Item {
    id: root
    property var popup
    property var ui
    property string name
    // Dialogs with their own Esc handling set this to false.
    property bool escCloses: true

    Binding {
        target: root.popup
        property: "closePolicy"
        value: Popup.NoAutoClose
    }
    Connections {
        target: root.ui
        function onDialog_changed(changed) {
            if (changed !== root.name)
                return
            if (root.ui[root.name + "Open"])
                root.popup.open()
            else
                root.popup.close()
        }
    }
    // Closed by something other than the store (window system):
    // report it so the store state follows.
    Connections {
        target: root.popup
        function onClosed() {
            root.ui.close_dialog(root.name)
        }
    }
    Shortcut {
        sequences: ["Esc"]
        enabled: root.escCloses && root.popup.visible
        onActivated: root.ui.close_dialog(root.name)
    }
}
