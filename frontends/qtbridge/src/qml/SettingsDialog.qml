// Settings window port (SettingsDialog.ui + SettingsDialog):
// separate modal window, categories on the left, stacked pages on
// the right, OK/Cancel/Apply. Headed sections divided by 1px
// separators in the stock style; combos are 1px bordered boxes
// spanning the row, the scale slider paints a groove/handle pair,
// and the button row sits under its own divider. Reports-only:
// Apply stays disabled until something differs; persists on OK
// and Apply alike; restart notice tracks the scale alone.
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Window {
    id: root
    title: "Settings"
    width: 600
    height: contentCol.implicitHeight + 24
    minimumWidth: 600
    minimumHeight: contentCol.implicitHeight + 24
    modality: Qt.ApplicationModal
    visible: false
    color: theme ? theme.backgroundPrimary : "white"
    onVisibleChanged: {
        // Live scale/theme previews revert when the dialog closes
        // without saving (OK/Apply persist first via backend.save(),
        // so the revert is a no-op there; Cancel/Esc/[X] restore
        // the applied scale and theme).
        if (!visible && theme && backend) {
            theme.fontScale = backend.appliedScale > 0 ? backend.appliedScale : 1.0
            backend.theme = backend.appliedTheme
            acceptedSettings()
        }
    }

    property var backend
    property var theme
    signal acceptedSettings()

    function openDialog() {
        backend.reload()
        scaleSlider.value = backend.scale
        if (theme && backend)
            theme.fontScale = backend.appliedScale > 0 ? backend.appliedScale : 1.0
        themeCombo.currentIndex = Math.max(0, ["system", "light", "dark"].indexOf(backend.theme))
        readingCombo.currentIndex = Math.max(0, ["kana", "hepburn", "kunrei"].indexOf(backend.reading))
        updatesBox.checked = backend.checkUpdates
        visible = true
    }

    function applySettings() {
        if (backend.save())
            restartNotice.visible = true
        acceptedSettings()
    }

    Shortcut {
        sequences: ["Esc"]
        onActivated: root.visible = false
    }

    ColumnLayout {
        id: contentCol
        anchors.fill: parent
        anchors.margins: 12
        spacing: 12

        RowLayout {
            Layout.fillWidth: true
            Layout.fillHeight: true
            spacing: theme ? theme.spacingMedium : 16
            ListView {
                id: categoryList
                Layout.preferredWidth: 160
                Layout.maximumWidth: 160
                Layout.fillHeight: true
                clip: true
                model: ["Appearance", "Updates"]
                currentIndex: 0
                delegate: ItemDelegate {
                    required property var modelData
                    required property int index
                    width: categoryList.width
                    text: modelData
                    font: theme ? theme.bodyFont : undefined
                    highlighted: categoryList.currentIndex === index
                    onClicked: categoryList.currentIndex = index
                }
            }
            Rectangle {
                // 1px divider between the category list and the page,
                // like the stock preference panes.
                Layout.fillHeight: true
                width: 1
                color: theme ? theme.strokeColor : "gray"
            }
            StackLayout {
                Layout.fillWidth: true
                Layout.fillHeight: true
                currentIndex: categoryList.currentIndex

                ColumnLayout {
                    spacing: theme ? theme.spacingSmall : 8
                    // Section: interface scale (headed sections with
                    // 1px separators, caption/control breathing room).
                    Label {
                        text: "Interface scale"
                        font: theme ? theme.largeBodyBoldFont : undefined
                        color: theme ? theme.fontPrimaryColor : "black"
                    }
                    RowLayout {
                        Layout.fillWidth: true
                        Layout.topMargin: 2
                        Layout.bottomMargin: 2
                        Slider {
                            id: scaleSlider
                            Layout.fillWidth: true
                            palette.highlight: theme ? theme.accentColor : undefined
                            palette.button: theme ? theme.buttonColor : undefined
                            palette.windowText: theme ? theme.fontSecondaryColor : undefined
                            from: 75
                            to: 200
                            stepSize: 25
                            snapMode: Slider.SnapAlways
                            // Stock-style groove with an accent fill plus
                            // a bordered round handle.
                            background: Rectangle {
                                x: scaleSlider.leftPadding
                                y: scaleSlider.topPadding + scaleSlider.availableHeight / 2 - height / 2
                                implicitWidth: 200
                                implicitHeight: 6
                                width: scaleSlider.availableWidth
                                height: implicitHeight
                                radius: 3
                                color: theme ? theme.backgroundTertiary : "#e0e0e0"
                                border.width: theme ? theme.borderWidth : 1
                                border.color: theme ? theme.strokeColor : "gray"
                                Rectangle {
                                    width: scaleSlider.visualPosition * parent.width
                                    height: parent.height
                                    radius: parent.radius
                                    color: theme ? theme.accentColor : "orange"
                                }
                            }
                            handle: Rectangle {
                                x: scaleSlider.leftPadding + scaleSlider.visualPosition * (scaleSlider.availableWidth - width)
                                y: scaleSlider.topPadding + scaleSlider.availableHeight / 2 - height / 2
                                implicitWidth: 18
                                implicitHeight: 18
                                radius: 9
                                color: theme ? theme.buttonColor : "lightgray"
                                border.width: theme ? theme.borderWidth : 1
                                border.color: theme ? theme.strokeColor : "gray"
                            }
                            // Live preview: the dialog (fonts, scaled
                            // buttons, content-driven minimumHeight)
                            // follows the slider with no lag; Cancel /
                            // close reverts via onVisibleChanged, OK /
                            // Apply persist via backend.save().
                            onValueChanged: {
                                if (value < 75 || value > 200)
                                    return
                                if (backend)
                                    backend.scale = value
                                if (theme)
                                    theme.fontScale = value / 100
                            }
                        }
                        Label { text: backend ? backend.scale + "%" : "100%"; font: theme ? theme.bodyFont : undefined; color: theme ? theme.fontPrimaryColor : "black" }
                    }
                    Label {
                        Layout.fillWidth: true
                        text: "Changing the scale restarts the application."
                        font: theme ? theme.bodyFont : undefined
                        color: theme ? theme.fontSecondaryColor : "gray"
                        wrapMode: Text.Wrap
                    }
                    Label {
                        id: restartNotice
                        visible: false
                        Layout.fillWidth: true
                        text: "Restart to apply the new scale."
                        font: theme ? theme.bodyFont : undefined
                        color: theme ? theme.fontSecondaryColor : "gray"
                        wrapMode: Text.Wrap
                    }
                    Rectangle {
                        Layout.fillWidth: true
                        Layout.topMargin: 8
                        Layout.bottomMargin: 8
                        height: 1
                        color: theme ? theme.strokeColor : "gray"
                    }
                    // Section: theme (light/dark/system, applied live;
                    // no restart needed unlike scale).
                    Label {
                        text: "Theme"
                        font: theme ? theme.largeBodyBoldFont : undefined
                        color: theme ? theme.fontPrimaryColor : "black"
                    }
                    ComboBox {
                        id: themeCombo
                        Layout.fillWidth: true
                        Layout.topMargin: 2
                        Layout.bottomMargin: 2
                        font: theme ? theme.bodyFont : undefined
                        model: ["System default", "Light", "Dark"]
                        palette.button: theme ? theme.textFieldColor : undefined
                        palette.buttonText: theme ? theme.fontPrimaryColor : undefined
                        palette.window: theme ? theme.popupColor : undefined
                        palette.windowText: theme ? theme.fontPrimaryColor : undefined
                        palette.text: theme ? theme.fontPrimaryColor : undefined
                        palette.highlight: theme ? theme.accentColor : undefined
                        palette.highlightedText: theme ? theme.whiteColor : undefined
                        // 1px bordered box spanning the row.
                        background: Rectangle {
                            implicitWidth: 120
                            implicitHeight: 32
                            radius: theme ? theme.radius : 3
                            color: theme ? theme.textFieldColor : "white"
                            border.width: theme ? theme.borderWidth : 1
                            border.color: theme ? theme.strokeColor : "gray"
                        }
                        contentItem: Text {
                            leftPadding: 8
                            rightPadding: themeCombo.indicator.width + 12
                            text: themeCombo.displayText
                            font: themeCombo.font
                            color: theme ? theme.fontPrimaryColor : "black"
                            verticalAlignment: Text.AlignVCenter
                            elide: Text.ElideRight
                        }
                        indicator: Text {
                            x: themeCombo.width - width - 8
                            y: (themeCombo.height - height) / 2
                            text: "▾"
                            font: themeCombo.font
                            color: theme ? theme.fontSecondaryColor : "gray"
                        }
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
                        Layout.topMargin: 8
                        Layout.bottomMargin: 8
                        height: 1
                        color: theme ? theme.strokeColor : "gray"
                    }
                    // Section: readings.
                    Label {
                        text: "Readings"
                        font: theme ? theme.largeBodyBoldFont : undefined
                        color: theme ? theme.fontPrimaryColor : "black"
                    }
                    Label {
                        Layout.fillWidth: true
                        Layout.topMargin: 2
                        text: "Display script"
                        font: theme ? theme.bodyFont : undefined
                        color: theme ? theme.fontSecondaryColor : "gray"
                    }
                    ComboBox {
                        id: readingCombo
                        Layout.fillWidth: true
                        Layout.topMargin: 2
                        Layout.bottomMargin: 2
                        font: theme ? theme.bodyFont : undefined
                        palette.button: theme ? theme.textFieldColor : undefined
                        palette.buttonText: theme ? theme.fontPrimaryColor : undefined
                        palette.window: theme ? theme.popupColor : undefined
                        palette.windowText: theme ? theme.fontPrimaryColor : undefined
                        palette.text: theme ? theme.fontPrimaryColor : undefined
                        palette.highlight: theme ? theme.accentColor : undefined
                        palette.highlightedText: theme ? theme.whiteColor : undefined
                        background: Rectangle {
                            implicitWidth: 120
                            implicitHeight: 32
                            radius: theme ? theme.radius : 3
                            color: theme ? theme.textFieldColor : "white"
                            border.width: theme ? theme.borderWidth : 1
                            border.color: theme ? theme.strokeColor : "gray"
                        }
                        contentItem: Text {
                            leftPadding: 8
                            rightPadding: readingCombo.indicator.width + 12
                            text: readingCombo.displayText
                            font: readingCombo.font
                            color: theme ? theme.fontPrimaryColor : "black"
                            verticalAlignment: Text.AlignVCenter
                            elide: Text.ElideRight
                        }
                        indicator: Text {
                            x: readingCombo.width - width - 8
                            y: (readingCombo.height - height) / 2
                            text: "▾"
                            font: readingCombo.font
                            color: theme ? theme.fontSecondaryColor : "gray"
                        }
                        model: ["Kana", "R\u014dmaji (Hepburn)", "Romaji (Kunrei)"]
                    }
                    Item { Layout.fillHeight: true }
                }
                ColumnLayout {
                    CheckBox {
                        id: updatesBox
                        text: "Check for updates automatically"
                        font: theme ? theme.bodyFont : undefined
                        palette.windowText: theme ? theme.fontPrimaryColor : undefined
                        palette.buttonText: theme ? theme.fontPrimaryColor : undefined
                        palette.window: theme ? theme.popupColor : undefined
                        palette.base: theme ? theme.textFieldColor : undefined
                        palette.highlight: theme ? theme.accentColor : undefined
                        ToolTip.text: "Check on startup and every hour; uncheck to opt out"
                        ToolTip.visible: hovered
                    }
                    Item { Layout.fillHeight: true }
                }
            }
        }

        Rectangle {
            // Button-box divider above OK/Apply/Cancel.
            Layout.fillWidth: true
            height: 1
            color: theme ? theme.strokeColor : "gray"
        }
        RowLayout {
            Layout.fillWidth: true
            Item { Layout.fillWidth: true }
            MButton {
                theme: root.theme
                text: "✓ OK"
                primary: true
                minWidth: theme ? theme.dialogButtonMinWidth : 132
                buttonHeight: theme ? theme.dialogButtonHeight : 36
                onClicked: { root.applySettings(); root.visible = false }
            }
            MButton {
                theme: root.theme
                text: "Apply"
                minWidth: theme ? theme.dialogButtonMinWidth : 132
                buttonHeight: theme ? theme.dialogButtonHeight : 36
                enabled: backend ? backend.dirty : false
                onClicked: root.applySettings()
            }
            MButton {
                theme: root.theme
                text: "✕ Cancel"
                minWidth: theme ? theme.dialogButtonMinWidth : 132
                buttonHeight: theme ? theme.dialogButtonHeight : 36
                onClicked: root.visible = false
            }
        }
    }

    Component.onCompleted: {
        scaleSlider.onMoved.connect(() => { if (backend) backend.scale = scaleSlider.value; if (theme) theme.fontScale = scaleSlider.value / 100 })
        readingCombo.onActivated.connect(i => backend.reading = ["kana", "hepburn", "kunrei"][i])
        updatesBox.onToggled.connect(() => backend.checkUpdates = updatesBox.checked)
    }
}
