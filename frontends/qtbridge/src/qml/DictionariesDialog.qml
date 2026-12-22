// Dictionaries manager port (DictionaryManagerDialog.ui +
// DictionaryManagerRow.ui): separate modal window, info + notice
// labels, bold Required/Optional section headers, rows (name
// headline + status/version subtitle on the left, bordered action
// button on the right with a disabled bordered "Up to date" state),
// progress, bottom button row (Check for updates, Clear cached
// files, Open data directory, Close). Borders/separators come from
// the theme stroke token; the orange accent is untouched.
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Window {
    id: root
    title: "Dictionaries"
    width: 680
    height: 440
    minimumWidth: 600
    minimumHeight: 400
    modality: Qt.ApplicationModal
    visible: false
    color: theme ? theme.backgroundPrimary : "white"
    // Global widget theme at the window level (Fusion controls
    // inherit the app palette instead of the system one).
    palette.window: theme ? theme.backgroundPrimary : palette.window
    palette.windowText: theme ? theme.fontPrimaryColor : palette.windowText
    palette.button: theme ? theme.buttonColor : palette.button
    palette.buttonText: theme ? theme.fontPrimaryColor : palette.buttonText
    palette.text: theme ? theme.fontPrimaryColor : palette.text
    palette.base: theme ? theme.backgroundPrimary : palette.base
    palette.highlight: theme ? theme.accentColor : palette.highlight
    palette.highlightedText: theme ? theme.whiteColor : palette.highlightedText

    property var backend
    property var theme
    // Backend file set (store REQUIRED_FILES + OPTIONAL_FILES, pinned
    // by the store unit test): Clear cached files removes each one
    // through the existing remove_file slot, which ignores missing
    // files.
    property var managedFiles: ["jmdict.bin", "kanji.bin", "jmnedict.bin", "kokugo.bin", "handwriting"]

    function openDialog() {
        backend.refresh()
        visible = true
    }

    function clearCachedFiles() {
        for (var i = 0; i < managedFiles.length; i++)
            backend.remove_file(managedFiles[i])
    }

    function openDataDirectory() {
        Qt.openUrlExternally("file://" + backend.data_dir_path())
    }

    Shortcut {
        sequences: ["Esc"]
        onActivated: root.visible = false
    }

    ColumnLayout {
        anchors.fill: parent
        anchors.margins: 12
        spacing: 8
        Label {
            Layout.fillWidth: true
            text: backend ? backend.infoText : ""
            font: theme ? theme.bodyFont : undefined
            color: theme ? theme.fontPrimaryColor : "black"
            wrapMode: Text.Wrap
        }
        Label {
            Layout.fillWidth: true
            text: "English, Kanji and Handwriting are required; Names and Kokugo are optional."
            font: theme ? theme.bodyFont : undefined
            color: theme ? theme.fontSecondaryColor : "gray"
            wrapMode: Text.Wrap
        }
        ListView {
            id: rowList
            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true
            spacing: 6
            boundsBehavior: Flickable.StopAtBounds
            ScrollBar.vertical: ScrollBar {
                background: Rectangle { color: "transparent" }
                contentItem: Rectangle {
                    implicitWidth: 8
                    radius: 4
                    color: parent.pressed ? (theme ? theme.accentColor : "transparent") : (parent.hovered ? (theme ? theme.buttonHoverColor : "transparent") : (theme ? theme.buttonColor : "transparent"))
                }
            }
            model: root.backend
            section.property: "optional"
            section.criteria: ViewSection.FullString
            section.delegate: ColumnLayout {
                width: rowList.width
                spacing: 4
                Rectangle {
                    Layout.fillWidth: true
                    Layout.topMargin: 8
                    height: 1
                    color: theme ? theme.strokeColor : "gray"
                    visible: section === "true"
                }
                Label {
                    Layout.fillWidth: true
                    Layout.topMargin: section === "true" ? 0 : 4
                    text: section === "true" ? "Optional" : "Required"
                    font: theme ? theme.largeBodyBoldFont : undefined
                    color: theme ? theme.fontPrimaryColor : "black"
                }
            }
            delegate: ColumnLayout {
                required property var model
                required property int index
                width: ListView.view.width
                spacing: 2
                // Row layout (DictionaryManagerRow.ui): name headline
                // + status/version subtitle on the left, bordered
                // action button on the right, its own progress bar
                // while it downloads.
                RowLayout {
                    Layout.fillWidth: true
                    Layout.leftMargin: 8
                    Layout.rightMargin: 8
                    Layout.topMargin: 2
                    spacing: 8
                    Label {
                        text: model.label
                        font: theme ? theme.bodyBoldFont : undefined
                        color: theme ? theme.fontPrimaryColor : "black"
                        Layout.fillWidth: true
                        elide: Text.ElideRight
                    }
                    MButton {
                        theme: root.theme
                        // Widgets parity: a current file shows a
                        // disabled bordered "Up to date" state; an
                        // announced remote version reuses download.
                        // (Action text computed backend-side; the
                        // handwriting row adds sizes/flying state.)
                        text: model.action
                        enabled: !model.busy && model.action !== "Up to date" && model.action !== "Downloading…"
                        minWidth: 96
                        buttonHeight: 30
                        onClicked: root.backend.download(model.file, index)
                    }
                    MButton {
                        theme: root.theme
                        text: "Remove"
                        visible: model.present && model.optional
                        minWidth: 96
                        buttonHeight: 30
                        onClicked: root.backend.remove_file(model.file)
                    }
                }
                Label {
                    Layout.fillWidth: true
                    Layout.leftMargin: 8
                    Layout.rightMargin: 8
                    text: model.status
                    font: theme ? theme.bodyFont : undefined
                    color: theme ? theme.fontSecondaryColor : "gray"
                    wrapMode: Text.Wrap
                }
                ProgressBar {
                    Layout.fillWidth: true
                    Layout.leftMargin: 8
                    Layout.rightMargin: 8
                    visible: model.progress > 0 && model.progress < 100
                    value: model.progress / 100
                    // Themed track/fill (Fusion defaults read the
                    // system palette otherwise).
                    background: Rectangle {
                        implicitHeight: 6
                        radius: 3
                        clip: true
                        color: theme ? theme.backgroundSecondary : "transparent"
                        border.width: theme ? theme.borderWidth : 1
                        border.color: theme ? theme.strokeColor : "transparent"
                    }
                    contentItem: Rectangle {
                        radius: 3
                        color: theme ? theme.accentColor : "transparent"
                    }
                }
            }
        }
        Rectangle {
            Layout.fillWidth: true
            Layout.topMargin: 4
            Layout.bottomMargin: 4
            height: 1
            color: theme ? theme.strokeColor : "gray"
        }
        RowLayout {
            Layout.fillWidth: true
            spacing: 6
            MButton {
                theme: root.theme
                text: "Check for updates"
                minWidth: 0
                buttonHeight: theme ? theme.dialogButtonHeight : 36
                onClicked: root.backend.check_remote()
            }
            MButton {
                theme: root.theme
                text: "Clear cached files"
                minWidth: 0
                buttonHeight: theme ? theme.dialogButtonHeight : 36
                onClicked: root.clearCachedFiles()
            }
            MButton {
                theme: root.theme
                text: "Open data directory"
                minWidth: 0
                buttonHeight: theme ? theme.dialogButtonHeight : 36
                onClicked: root.openDataDirectory()
            }
            Item { Layout.fillWidth: true }
            MButton {
                theme: root.theme
                text: "Close"
                minWidth: theme ? theme.dialogButtonMinWidth : 132
                buttonHeight: theme ? theme.dialogButtonHeight : 36
                onClicked: root.visible = false
            }
        }
    }
}
