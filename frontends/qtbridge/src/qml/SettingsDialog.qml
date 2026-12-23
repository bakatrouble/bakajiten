// Settings dialog: modal Shadcn dialog, categories on the left,
// stacked pages on the right, OK/Apply/Cancel in the footer.
// Reports-only: Apply stays disabled until something differs;
// persists on OK and Apply alike.
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Shadcn as Sh

Sh.Dialog {
    id: root

    // Minimum width follows the content (page + footer buttons):
    // the scale slider applies live on release, and its wider
    // fonts/spacing would otherwise squeeze the page and push
    // the footer buttons out of the fixed 600px design width.
    readonly property real contentMinWidth: Math.max(contentCol.implicitWidth + 2 * Sh.Theme.space4, footerRow.implicitWidth + 2 * Sh.Theme.space4)
    property var backend
    // FontBackend (downloadable fonts page).
    property var fonts
    readonly property font bodyFont: Qt.font({
        "family": Sh.Theme.fontSans,
        "pointSize": 10 * Sh.Theme.uiScale
    })
    readonly property font bodyBoldFont: Qt.font({
        "family": Sh.Theme.fontSans,
        "pointSize": 10 * Sh.Theme.uiScale,
        "bold": true
    })
    readonly property font largeBodyBoldFont: Qt.font({
        "family": Sh.Theme.fontSans,
        "pointSize": 12 * Sh.Theme.uiScale,
        "bold": true
    })

    signal acceptedSettings

    function openDialog() {
        ui.open_dialog("settings")
    }
    // Load the backend values into the controls each time it opens.
    onAboutToShow: {
        backend.reload()
        scaleSlider.value = backend.scale
        if (backend)
            Sh.Theme.uiScale = backend.appliedScale > 0 ? backend.appliedScale : 1

        themeCombo.currentIndex = Math.max(0, ["system", "light", "dark"].indexOf(backend.theme))
        readingCombo.currentIndex = Math.max(0, ["kana", "hepburn", "kunrei"].indexOf(backend.reading))
        updatesBox.checked = backend.checkUpdates
    }

    function applySettings() {
        backend.save()
        acceptedSettings()
    }

    title: "Settings"
    width: contentMinWidth
    // A manual resize breaks the width binding; reassert the
    // floor so the popup cannot collapse below its content.
    // The visible guard matters: adjusting width during close
    // teardown recreates the popup window and re-shows it.
    onWidthChanged: {
        if (visible && width < contentMinWidth)
            width = contentMinWidth
    }
    // Closed popups are not polished, so the floor reads ~0 at
    // first open; follow it upward once polish lands.
    onOpened: width = contentMinWidth
    onContentMinWidthChanged: {
        if (visible && width < contentMinWidth)
            width = contentMinWidth
    }
    modal: true
    popupType: Popup.Window
    cornerRadius: 0
    showHeader: false
    anchors.centerIn: parent
    // Visibility is owned by the Rust UiState (single source of truth).
    property var ui
    UiDialog {
        popup: root
        ui: root.ui
        name: "settings"
    }
    onVisibleChanged: {
        // Live theme preview (and released scale) reverts when the dialog closes
        // without saving (OK/Apply persist first via backend.save(),
        // so the revert is a no-op there; Cancel/Esc/[X] restore
        // the applied scale and theme).
        if (!visible && backend) {
            Sh.Theme.uiScale = backend.appliedScale > 0 ? backend.appliedScale : 1
            backend.theme = backend.appliedTheme
            acceptedSettings()
        }
    }
    Component.onCompleted: {
        readingCombo.onActivated.connect(i => {
            return backend.reading = ["kana", "hepburn", "kunrei"][i]
        })
        updatesBox.onToggled.connect(() => {
            return backend.checkUpdates = updatesBox.checked
        })
    }

    ColumnLayout {
        id: contentCol

        anchors.fill: parent
        spacing: Sh.Theme.space3

        RowLayout {
            Layout.fillWidth: true
            Layout.fillHeight: true
            spacing: Sh.Theme.space4

            ListView {
                id: categoryList

                Layout.preferredWidth: 160 * Sh.Theme.uiScale
                Layout.maximumWidth: 160 * Sh.Theme.uiScale
                Layout.fillHeight: true
                clip: true
                model: ["Appearance", "Fonts", "Updates"]
                currentIndex: 0

                delegate: ItemDelegate {
                    id: catDelegate

                    required property var modelData
                    required property int index

                    width: categoryList.width
                    text: modelData
                    font: root.bodyFont
                    hoverEnabled: true
                    leftPadding: Sh.Theme.space2
                    rightPadding: Sh.Theme.space2
                    highlighted: categoryList.currentIndex === index
                    onClicked: categoryList.currentIndex = index

                    background: Rectangle {
                        radius: Sh.Theme.radiusMd
                        color: catDelegate.highlighted ? Sh.Theme.primary : (catDelegate.hovered ? Sh.Theme.accent : "transparent")
                    }

                    contentItem: Text {
                        text: catDelegate.text
                        font: catDelegate.font
                        color: catDelegate.highlighted ? Sh.Theme.primaryForeground : Sh.Theme.foreground
                        verticalAlignment: Text.AlignVCenter
                        elide: Text.ElideRight
                    }
                }
            }

            Rectangle {
                // 1px divider between the category list and the page.
                Layout.fillHeight: true
                Layout.preferredWidth: 1
                color: Sh.Theme.border
            }

            StackLayout {
                Layout.fillWidth: true
                Layout.fillHeight: true
                // Fixed page height (the tallest page, never the
                // current one) so switching tabs doesn't resize
                // the dialog.
                Layout.preferredHeight: Math.max(generalPage.implicitHeight, 360 * Sh.Theme.uiScale)
                currentIndex: categoryList.currentIndex

                ColumnLayout {
                    id: generalPage

                    spacing: Sh.Theme.space2

                    // Section: interface scale (headed sections with
                    // 1px separators, caption/control breathing room).
                    Label {
                        text: "Interface scale"
                        font: root.largeBodyBoldFont
                        color: Sh.Theme.foreground
                    }

                    RowLayout {
                        Layout.fillWidth: true
                        Layout.topMargin: Sh.Theme.space0_5
                        Layout.bottomMargin: Sh.Theme.space0_5

                        Sh.Slider {
                            id: scaleSlider

                            // Applies on release only: the whole
                            // window reflows at the new scale, so a
                            // live preview during the drag thrashes
                            // layout (and the dialog may resize out
                            // from under the thumb). Keyboard steps
                            // never press, so they apply at once.
                            // Close without saving reverts via
                            // onVisibleChanged; OK / Apply persist.
                            function applyScale() {
                                if (value < 75 || value > 200)
                                    return
                                if (backend)
                                    backend.scale = value

                                Sh.Theme.uiScale = value / 100
                            }

                            Layout.fillWidth: true
                            from: 75
                            to: 200
                            stepSize: 25
                            snapMode: Sh.Slider.SnapAlways
                            onValueChanged: {
                                if (!pressed)
                                    applyScale()
                            }
                            onPressedChanged: {
                                if (!pressed)
                                    applyScale()
                            }
                        }

                        Label {
                            text: scaleSlider.value + "%"
                            font: root.bodyFont
                            color: Sh.Theme.foreground
                        }
                    }

                    Rectangle {
                        Layout.fillWidth: true
                        Layout.topMargin: Sh.Theme.space2
                        Layout.bottomMargin: Sh.Theme.space2
                        Layout.preferredHeight: 1
                        color: Sh.Theme.border
                    }
                    // Section: theme (light/dark/system, applied live).

                    Label {
                        text: "Theme"
                        font: root.largeBodyBoldFont
                        color: Sh.Theme.foreground
                    }

                    Sh.Select {
                        id: themeCombo

                        Layout.fillWidth: true
                        Layout.topMargin: Sh.Theme.space0_5
                        Layout.bottomMargin: Sh.Theme.space0_5
                        model: ["System default", "Light", "Dark"]
                        ToolTip.text: "Color theme, applied immediately"
                        ToolTip.visible: hovered
                        // Live preview like the scale slider: Cancel /
                        // close reverts via onVisibleChanged, OK / Apply
                        // persist via backend.save().
                        onActivated: index => {
                            if (backend)
                                backend.theme = ["system", "light", "dark"][index]

                            root.acceptedSettings()
                        }
                    }

                    Rectangle {
                        Layout.fillWidth: true
                        Layout.topMargin: Sh.Theme.space2
                        Layout.bottomMargin: Sh.Theme.space2
                        Layout.preferredHeight: 1
                        color: Sh.Theme.border
                    }
                    // Section: readings.

                    Label {
                        text: "Readings"
                        font: root.largeBodyBoldFont
                        color: Sh.Theme.foreground
                    }

                    Label {
                        Layout.fillWidth: true
                        Layout.topMargin: Sh.Theme.space0_5
                        text: "Display script"
                        font: root.bodyFont
                        color: Sh.Theme.mutedForeground
                    }

                    Sh.Select {
                        id: readingCombo

                        Layout.fillWidth: true
                        Layout.topMargin: Sh.Theme.space0_5
                        Layout.bottomMargin: Sh.Theme.space0_5
                        model: ["Kana", "R\u014dmaji (Hepburn)", "Romaji (Kunrei)"]
                    }

                    Item {
                        Layout.fillHeight: true
                    }
                }

                FontsPage {
                    fonts: root.fonts
                }

                ColumnLayout {
                    Sh.Checkbox {
                        id: updatesBox

                        text: "Check for updates automatically"
                        ToolTip.text: "Check on startup and every hour; uncheck to opt out"
                        ToolTip.visible: hovered
                    }

                    Item {
                        Layout.fillHeight: true
                    }
                }
            }
        }
    }

    footerContent: RowLayout {
        id: footerRow

        spacing: Sh.Theme.space2

        Item {
            Layout.fillWidth: true
        }

        Sh.Button {
            variant: Sh.Button.Default
            text: "✓ OK"
            onClicked: {
                root.applySettings()
                ui.close_dialog("settings")
            }
        }

        Sh.Button {
            variant: Sh.Button.Secondary
            text: "Apply"
            enabled: backend ? backend.dirty : false
            onClicked: root.applySettings()
        }

        Sh.Button {
            variant: Sh.Button.Secondary
            text: "✕ Cancel"
            onClicked: ui.close_dialog("settings")
        }
    }
}
