// Dictionaries manager: modal Shadcn dialog, info + notice labels,
// bold Required/Optional section headers, rows (name headline +
// status/version subtitle on the left, bordered action button on
// the right with a disabled bordered "Up to date" state), progress,
// and a footer button row (Check for updates, Clear cached files,
// Open data directory, Close).
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Shadcn as Sh

Sh.Dialog {
    id: root
    title: "Dictionaries"
    // Minimum width follows the footer buttons (content only, no
    // design-width floor): the Window enforces it in the WM.
    readonly property real contentMinWidth: footerRow.implicitWidth + 2 * Sh.Theme.space4
    width: contentMinWidth
    minimumWidth: contentMinWidth
    height: 440
    modal: true
    popupType: Popup.Window
    cornerRadius: 0
    showHeader: false
    visible: false
    // Not closable while required files are missing: refuse the
    // WM close request (X button) so the dialog stays up until
    // the downloads land. Esc and the Close button gate likewise.
    onClosing: close => {
        if (backend && backend.requiredMissing) {
            close.accepted = false
            backend.infoText = "Download the required dictionaries first."
        }
    }

    property var backend
    // Backend file set (store REQUIRED_FILES + OPTIONAL_FILES, pinned
    // by the store unit test): Clear cached files removes each one
    // through the existing remove_file slot, which ignores missing
    // files.
    property var managedFiles: ["jmdict.bin", "kanji.bin", "jmnedict.bin", "kokugo.bin", "handwriting"]

    readonly property font bodyFont: Qt.font({
        family: Sh.Theme.fontSans,
        pointSize: 10 * Sh.Theme.uiScale
    })
    readonly property font bodyBoldFont: Qt.font({
        family: Sh.Theme.fontSans,
        pointSize: 10 * Sh.Theme.uiScale,
        bold: true
    })
    readonly property font largeBodyBoldFont: Qt.font({
        family: Sh.Theme.fontSans,
        pointSize: 12 * Sh.Theme.uiScale,
        bold: true
    })

    function openDialog() {
        backend.refresh()
        visible = true
    }

    function clearCachedFiles() {
        for (let i = 0; i < managedFiles.length; i++)
            backend.remove_file(managedFiles[i])
    }

    function openDataDirectory() {
        Qt.openUrlExternally("file://" + backend.data_dir_path())
    }

    Shortcut {
        sequences: ["Esc"]
        onActivated: {
            if (root.backend && root.backend.requiredMissing)
                root.backend.infoText = "Download the required dictionaries first."
            else
                root.visible = false
        }
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: Sh.Theme.space2
        Label {
            Layout.fillWidth: true
            text: backend ? backend.infoText : ""
            font: root.bodyFont
            color: Sh.Theme.foreground
            wrapMode: Text.Wrap
        }
        Rectangle {
            Layout.fillWidth: true
            Layout.fillHeight: true
            color: Sh.Theme.background
            ListView {
                id: rowList
                anchors.fill: parent
                clip: true
                spacing: Sh.Theme.space1_5
                boundsBehavior: Flickable.StopAtBounds
                ScrollBar.vertical: ScrollBar {}
                model: root.backend
                section.property: "optional"
                section.criteria: ViewSection.FullString
                section.delegate: ColumnLayout {
                    width: rowList.width
                    spacing: Sh.Theme.space1
                    Rectangle {
                        Layout.fillWidth: true
                        Layout.topMargin: Sh.Theme.space2
                        Layout.preferredHeight: 1
                        color: Sh.Theme.border
                        visible: section === "true"
                    }
                    Label {
                        Layout.fillWidth: true
                        Layout.leftMargin: Sh.Theme.space2
                        Layout.topMargin: section === "true" ? 0 : Sh.Theme.space1
                        text: section === "true" ? "Optional" : "Required"
                        font: root.largeBodyBoldFont
                        color: Sh.Theme.foreground
                    }
                }
                delegate: ColumnLayout {
                    required property var model
                    required property int index
                    width: ListView.view.width
                    spacing: Sh.Theme.space0_5
                    // Row layout: name headline + status/version subtitle
                    // on the left, bordered action button on the right,
                    // its own progress bar while it downloads.
                    RowLayout {
                        Layout.fillWidth: true
                        Layout.leftMargin: Sh.Theme.space2
                        Layout.rightMargin: Sh.Theme.space4
                        Layout.topMargin: Sh.Theme.space0_5
                        spacing: Sh.Theme.space2
                        Label {
                            text: model.label
                            font: root.bodyBoldFont
                            color: Sh.Theme.foreground
                            Layout.fillWidth: true
                            elide: Text.ElideRight
                        }
                        Sh.Button {
                            // Widgets parity: a current file shows a
                            // disabled bordered "Up to date" state; an
                            // announced remote version reuses download.
                            // (Action text computed backend-side; the
                            // handwriting row adds sizes/flying state.)
                            variant: Sh.Button.Secondary
                            text: model.action
                            enabled: !model.busy && model.action !== "Up to date" && model.action !== "Downloading…"
                            onClicked: root.backend.download(model.file, index)
                        }
                        Sh.Button {
                            variant: Sh.Button.Secondary
                            text: "Remove"
                            visible: model.present && model.optional
                            onClicked: root.backend.remove_file(model.file)
                        }
                    }
                    Label {
                        Layout.fillWidth: true
                        Layout.leftMargin: Sh.Theme.space2
                        Layout.rightMargin: Sh.Theme.space4
                        text: model.status
                        font: root.bodyFont
                        color: Sh.Theme.mutedForeground
                        wrapMode: Text.Wrap
                    }
                    Sh.Progress {
                        Layout.fillWidth: true
                        Layout.leftMargin: Sh.Theme.space2
                        Layout.rightMargin: Sh.Theme.space4
                        visible: model.progress > 0 && model.progress < 100
                        value: model.progress
                    }
                }
            }
        }
    }

    footerContent: RowLayout {
        id: footerRow
        spacing: Sh.Theme.space1_5
        Sh.Button {
            variant: Sh.Button.Secondary
            text: "Check for updates"
            onClicked: root.backend.check_remote()
        }
        Sh.Button {
            variant: Sh.Button.Secondary
            text: "Update all"
            onClicked: root.backend.update_all()
        }
        Sh.Button {
            variant: Sh.Button.Secondary
            text: "Clear cached files"
            onClicked: root.clearCachedFiles()
        }
        Sh.Button {
            variant: Sh.Button.Secondary
            text: "Open data directory"
            onClicked: root.openDataDirectory()
        }
        Item {
            Layout.fillWidth: true
        }
        Sh.Button {
            variant: Sh.Button.Secondary
            text: "✕ Close"
            enabled: !root.backend || !root.backend.requiredMissing
            onClicked: root.visible = false
        }
    }
}
