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
    // Minimum width is exactly the visible footer buttons row
    // (the widest part): the dialog fits the buttons it shows,
    // with no reserved space for hidden bulk buttons.
    readonly property real contentMinWidth: footerRow.implicitWidth + 2 * Sh.Theme.space4
    width: contentMinWidth
    // A manual resize breaks the width binding; reassert the
    // floor so the popup cannot collapse below its content.
    // The visible guard matters: adjusting width during close
    // teardown recreates the popup window and re-shows it.
    onWidthChanged: {
        if (visible && width < contentMinWidth)
            width = contentMinWidth
    }
    // The popup window is created at open from the current
    // (possibly pre-polish) width and breaks the binding, so
    // reassert the floor on open — and whenever the floor
    // grows after polish/fonts settle (closed popups are not
    // polished, so the first open reads implicit widths ~0).
    onOpened: width = contentMinWidth
    onContentMinWidthChanged: {
        if (visible && width < contentMinWidth)
            width = contentMinWidth
    }
    height: 440
    modal: true
    popupType: Popup.Window
    cornerRadius: 0
    showHeader: false
    anchors.centerIn: parent
    visible: false
    // While required files are missing, any close path exits
    // the app instead (the app is unusable without them).
    onClosed: {
        if (backend && backend.requiredMissing)
            Qt.quit()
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

    function fmtMb(bytes) {
        return (bytes / 1048576).toFixed(1) + " MB"
    }

    // Row texts compose here from backend data roles
    // (present/version/update_version/size/local_size/busy;
    // roles are verbatim field names).
    function rowStatus(m) {
        if (m.busy)
            return m.file === "handwriting" ? "Downloading handwriting model…" : "Downloading…"
        if (!m.present)
            return "Not downloaded"
        if (m.file === "handwriting")
            return "Downloaded (" + fmtMb(m.local_size) + ")"
        let s = m.version ? "Ready · " + m.version : "Ready"
        if (m.update_version)
            s += " · update " + m.update_version + " available"
        return s
    }

    function rowAction(m) {
        if (m.busy)
            return "Downloading…"
        if (!m.present)
            return m.size > 0 ? "Download (" + fmtMb(m.size) + ")" : "Download"
        if (m.update_version)
            return m.size > 0 ? "Update (" + fmtMb(m.size) + ")" : "Update"
        return "Up to date"
    }

    function openDialog() {
        backend.refresh()
        // Fresh manifest on every open (C++ parity): sizes and
        // stale markers are known without a manual check first.
        backend.check_remote()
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
                Qt.quit()
            else
                root.visible = false
        }
    }

    Connections {
        target: root.backend
        function onDownload_failed(message) {
            errorDialog.message = message
            errorDialog.open()
        }
    }

    Sh.Dialog {
        id: errorDialog
        property string message
        title: "Download failed"
        modal: true
        popupType: Popup.Window
        cornerRadius: 0
        showHeader: false
        anchors.centerIn: parent
        width: 480 * Sh.Theme.uiScale
        ColumnLayout {
            anchors.fill: parent
            Label {
                Layout.fillWidth: true
                wrapMode: Text.Wrap
                font: root.bodyFont
                color: Sh.Theme.foreground
                text: errorDialog.message
            }
        }
        footerContent: RowLayout {
            Item {
                Layout.fillWidth: true
            }
            Sh.Button {
                variant: Sh.Button.Default
                text: "OK"
                onClicked: errorDialog.close()
            }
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
                            variant: Sh.Button.Secondary
                            text: root.rowAction(model)
                            enabled: !model.busy && (model.update_version !== "" || !model.present)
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
                        text: root.rowStatus(model)
                        font: root.bodyFont
                        color: Sh.Theme.mutedForeground
                        wrapMode: Text.Wrap
                    }
                    Sh.Progress {
                        Layout.fillWidth: true
                        Layout.leftMargin: Sh.Theme.space2
                        Layout.rightMargin: Sh.Theme.space4
                        visible: model.busy
                        value: model.progress
                    }
                }
            }
        }
    }

    // Footer (C++ DictionaryManagerDialog.ui order): Download
    // required / Update all (sized, visibility by state), Check
    // for updates, Clear cached files, Open data directory,
    // stretch, Close. Bulk buttons disable while downloading.
    footerContent: RowLayout {
        id: footerRow
        spacing: Sh.Theme.space1_5
        Sh.Button {
            id: requiredBtn
            variant: Sh.Button.Secondary
            visible: root.backend && root.backend.requiredMissing
            text: root.backend && root.backend.requiredTotalKnown ? "Download required (" + root.fmtMb(root.backend.requiredTotalBytes) + ")" : "Download required"
            enabled: !root.backend || !root.backend.downloadsBusy
            onClicked: root.backend.download_required()
        }
        Sh.Button {
            id: updateAllBtn
            variant: Sh.Button.Secondary
            visible: root.backend && root.backend.hasUpdates
            text: root.backend && root.backend.updateTotalKnown ? "Update all (" + root.fmtMb(root.backend.updateTotalBytes) + ")" : "Update all"
            enabled: !root.backend || !root.backend.downloadsBusy
            onClicked: root.backend.update_all()
        }
        Sh.Button {
            id: checkBtn
            variant: Sh.Button.Secondary
            text: "Check for updates"
            enabled: !root.backend || !root.backend.downloadsBusy
            onClicked: root.backend.check_remote()
        }
        Sh.Button {
            id: clearBtn
            variant: Sh.Button.Secondary
            text: "Clear cached files"
            enabled: !root.backend || !root.backend.downloadsBusy
            onClicked: root.clearCachedFiles()
        }
        Sh.Button {
            id: openDirBtn
            variant: Sh.Button.Secondary
            text: "Open data directory"
            onClicked: root.openDataDirectory()
        }
        Item {
            Layout.fillWidth: true
        }
        Sh.Button {
            id: closeBtn
            objectName: "dictCloseBtn"
            variant: Sh.Button.Secondary
            text: "Close"
            onClicked: {
                if (root.backend && root.backend.requiredMissing)
                    Qt.quit()
                else
                    root.visible = false
            }
        }
    }
}
