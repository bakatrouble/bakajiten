// Self-update dialogs (port of the C++ UpdatePrompt /
// UpdateProgress / message boxes): driven entirely by the
// UpdateBackend state property. The backend owns checking,
// downloading and install planning; QML owns presentation.
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Shadcn as Sh

Item {
    id: root
    visible: false

    property var backend
    readonly property bool hasArtifact: backend && backend.hasArtifact
    readonly property font bodyFont: Qt.font({
        family: Sh.Theme.fontSans,
        pointSize: 10 * Sh.Theme.uiScale
    })

    // C++ UpdateProgress formatting, ported verbatim.
    function fmtSize(bytes) {
        const kb = 1024
        const mb = 1024 * kb
        if (bytes < 0)
            return "—"
        if (bytes >= 10 * mb)
            return (bytes / mb).toFixed(1) + " MB"
        if (bytes >= mb)
            return (bytes / mb).toFixed(2) + " MB"
        if (bytes >= 10 * kb)
            return Math.round(bytes / kb) + " KB"
        if (bytes >= kb)
            return (bytes / kb).toFixed(1) + " KB"
        return bytes + " B"
    }
    function fmtSpeed(bps) {
        return bps > 0.5 ? fmtSize(Math.round(bps)) + "/s" : "—"
    }
    function fmtEta(secs) {
        if (secs < 0 || secs > 99 * 3600)
            return "—"
        const mm = String(Math.floor(secs / 60)).padStart(2, "0")
        const ss = String(secs % 60).padStart(2, "0")
        return mm + ":" + ss
    }

    Connections {
        target: root.backend
        function onStateChanged() {
            const s = root.backend.state
            if (s === "update" || s === "notice") {
                skipBox.checked = false
                promptDialog.open()
            } else {
                promptDialog.close()
            }
            if (s === "downloading")
                progressDialog.open()
            else
                progressDialog.close()
            if (s === "ready")
                confirmDialog.open()
            else
                confirmDialog.close()
            if (s === "upToDate" || s === "failed")
                infoDialog.open()
            else
                infoDialog.close()
        }
    }

    Sh.Dialog {
        id: promptDialog
        title: root.hasArtifact ? "Update available" : "Update notice"
        modal: true
        popupType: Popup.Window
        cornerRadius: 0
        showHeader: false
        anchors.centerIn: parent
        width: 560 * Sh.Theme.uiScale
        // X/Esc close mirrors Later (skip checkbox honored).
        onClosed: {
            if (root.backend && (root.backend.state === "update" || root.backend.state === "notice"))
                root.backend.prompt_later(skipBox.checked)
        }
        ColumnLayout {
            anchors.fill: parent
            spacing: Sh.Theme.space2
            Label {
                Layout.fillWidth: true
                wrapMode: Text.Wrap
                font: root.bodyFont
                color: Sh.Theme.foreground
                text: root.hasArtifact ? "bakajiten " + root.backend.version + " is available (you have " + root.backend.current_version() + ")." : "bakajiten " + root.backend.version + " is available, but it has no build for this platform yet."
            }
            Flickable {
                visible: root.backend && root.backend.notes !== ""
                Layout.fillWidth: true
                Layout.preferredHeight: Math.min(220 * Sh.Theme.uiScale, notesLabel.implicitHeight)
                contentHeight: notesLabel.implicitHeight
                clip: true
                boundsBehavior: Flickable.StopAtBounds
                Label {
                    id: notesLabel
                    width: parent.width
                    wrapMode: Text.Wrap
                    font: root.bodyFont
                    color: Sh.Theme.foreground
                    text: root.backend ? root.backend.notes : ""
                }
                ScrollBar.vertical: ScrollBar {}
            }
            Sh.Checkbox {
                id: skipBox
                text: "Do not notify about this version"
            }
        }
        footerContent: RowLayout {
            spacing: Sh.Theme.space1_5
            Item {
                Layout.fillWidth: true
            }
            Sh.Button {
                visible: root.hasArtifact
                variant: Sh.Button.Default
                text: "Download"
                onClicked: root.backend.prompt_download(skipBox.checked)
            }
            Sh.Button {
                visible: root.hasArtifact
                variant: Sh.Button.Secondary
                text: "Later"
                onClicked: root.backend.prompt_later(skipBox.checked)
            }
            Sh.Button {
                visible: !root.hasArtifact
                variant: Sh.Button.Secondary
                text: "Close"
                onClicked: root.backend.prompt_later(skipBox.checked)
            }
        }
    }

    Sh.Dialog {
        id: progressDialog
        title: "Downloading bakajiten " + (root.backend ? root.backend.version : "")
        modal: false
        popupType: Popup.Window
        cornerRadius: 0
        showHeader: false
        anchors.centerIn: parent
        width: 420 * Sh.Theme.uiScale
        // Closing the modeless dialog cancels the download.
        onClosed: {
            if (root.backend && root.backend.state === "downloading")
                root.backend.cancel_download()
        }
        ColumnLayout {
            anchors.fill: parent
            spacing: Sh.Theme.space2
            Sh.Progress {
                Layout.fillWidth: true
                value: root.backend ? root.backend.progressPermille / 10 : 0
            }
            Label {
                font: root.bodyFont
                color: Sh.Theme.foreground
                text: "Speed: " + root.fmtSpeed(root.backend ? root.backend.speedBps : 0)
            }
            Label {
                font: root.bodyFont
                color: Sh.Theme.foreground
                text: root.backend && root.backend.totalBytes > 0 ? "Downloaded: " + root.fmtSize(root.backend.receivedBytes) + " / " + root.fmtSize(root.backend.totalBytes) : "Downloaded: " + root.fmtSize(root.backend ? root.backend.receivedBytes : 0)
            }
            Label {
                font: root.bodyFont
                color: Sh.Theme.foreground
                text: "Remaining: " + root.fmtEta(root.backend ? root.backend.etaSecs : -1)
            }
        }
        footerContent: RowLayout {
            spacing: Sh.Theme.space1_5
            Item {
                Layout.fillWidth: true
            }
            Sh.Button {
                variant: Sh.Button.Secondary
                text: "Cancel"
                onClicked: root.backend.cancel_download()
            }
        }
    }

    Sh.Dialog {
        id: confirmDialog
        title: root.backend ? root.backend.messageTitle : ""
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
                text: root.backend ? root.backend.messageText : ""
            }
        }
        footerContent: RowLayout {
            spacing: Sh.Theme.space1_5
            Item {
                Layout.fillWidth: true
            }
            Sh.Button {
                variant: Sh.Button.Secondary
                text: "Later"
                onClicked: root.backend.dismiss()
            }
            Sh.Button {
                variant: Sh.Button.Default
                text: "Restart"
                onClicked: {
                    if (root.backend.restart_now())
                        Qt.quit()
                }
            }
        }
    }

    Sh.Dialog {
        id: infoDialog
        title: root.backend ? root.backend.messageTitle : ""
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
                text: root.backend ? root.backend.messageText : ""
            }
        }
        footerContent: RowLayout {
            spacing: Sh.Theme.space1_5
            Item {
                Layout.fillWidth: true
            }
            Sh.Button {
                variant: Sh.Button.Default
                text: "OK"
                onClicked: root.backend.dismiss()
            }
        }
    }
}
