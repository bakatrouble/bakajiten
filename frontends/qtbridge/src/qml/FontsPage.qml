// Settings > Fonts: a system-font picker (autocomplete, each row
// previewed in its own family) and the downloadable fonts. Choices
// apply immediately through FontBackend; the font only fills in
// kana, kanji and Hangul, the UI keeps its own face.
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Shadcn as Sh

ColumnLayout {
    id: root

    // FontBackend.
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

    // Combobox rows: "System default" + Japanese-capable families.
    property var families: []
    // Primary-font rows: "Default" + every installed family.
    property var latinFamilies: []

    function reloadFamilies() {
        let rows = [
            {
                "value": "",
                "label": "System default"
            }
        ]
        if (fonts) {
            for (const f of fonts.japanese_families())
                rows.push({
                    "value": f,
                    "label": f
                })
        }
        families = rows
        let all = [
            {
                "value": "",
                "label": "Default"
            }
        ]
        if (fonts) {
            for (const f of fonts.all_families())
                all.push({
                    "value": f,
                    "label": f
                })
        }
        latinFamilies = all
    }

    // The set changes when a font is downloaded or removed.
    onVisibleChanged: if (visible)
        reloadFamilies()
    Component.onCompleted: reloadFamilies()
    spacing: Sh.Theme.space2

    Label {
        text: "Fonts"
        font: root.largeBodyBoldFont
        color: Sh.Theme.foreground
    }
    // Header, info line and the system picker stay put; only the
    // downloadable list scrolls.
    Label {
        Layout.fillWidth: true
        Layout.preferredWidth: 1
        text: root.fonts ? root.fonts.infoText || "The primary font is the interface and Latin text; the system and downloadable fonts below fill in kana, kanji and Hangul." : ""
        font: root.bodyFont
        color: Sh.Theme.mutedForeground
        wrapMode: Text.Wrap
    }

    Label {
        text: "Primary font"
        font: root.bodyBoldFont
        color: Sh.Theme.foreground
    }

    Sh.Combobox {
        Layout.fillWidth: true
        placeholder: "Default"
        emptyText: "No matching font"
        model: root.latinFamilies
        currentValue: root.fonts ? root.fonts.latinFamily : ""
        onActivated: value => root.fonts.select_latin(value)

        // Rows draw the family name in the family itself.
        labelDelegate: Text {
            text: parent.label
            font.family: parent.value !== "" ? parent.value : Qt.application.font.family
            font.pointSize: 11 * Sh.Theme.uiScale
            color: parent.highlighted ? Sh.Theme.accentForeground : Sh.Theme.foreground
            elide: Text.ElideRight
        }
    }

    Label {
        text: "System font (kana, kanji, Hangul)"
        font: root.bodyBoldFont
        color: Sh.Theme.foreground
    }

    Sh.Combobox {
        id: systemFontBox

        Layout.fillWidth: true
        placeholder: "System default"
        emptyText: "No matching font"
        // Japanese-capable families (see reloadFamilies) plus a
        // "System default" row that clears the choice.
        model: root.families
        currentValue: root.fonts ? root.fonts.systemFamily : ""
        onActivated: value => {
            return root.fonts.select_system(value)
        }

        // Rows draw the family name in the family itself.
        labelDelegate: Item {
            id: row

            readonly property string family: parent.value !== "" ? parent.value : Qt.application.font.family
            readonly property color ink: parent.highlighted ? Sh.Theme.accentForeground : Sh.Theme.foreground

            width: parent.width
            implicitHeight: Math.max(nameText.implicitHeight, sampleText.implicitHeight)

            Text {
                id: nameText

                anchors.left: parent.left
                anchors.right: sampleText.visible ? sampleText.left : parent.right
                anchors.rightMargin: Sh.Theme.space2
                anchors.verticalCenter: parent.verticalCenter
                text: row.parent.label
                font.family: row.family
                font.pointSize: 11 * Sh.Theme.uiScale
                color: row.ink
                elide: Text.ElideRight
            }

            // Japanese sample, right-aligned, in the same family.
            Text {
                id: sampleText

                anchors.right: parent.right
                anchors.verticalCenter: parent.verticalCenter
                visible: row.parent.value !== ""
                text: "\u3042\u30A2\u4E9C"
                font.family: row.family
                font.pointSize: 11 * Sh.Theme.uiScale
                color: row.ink
            }
        }
    }

    Rectangle {
        Layout.fillWidth: true
        Layout.topMargin: Sh.Theme.space1
        Layout.preferredHeight: 1
        color: Sh.Theme.border
    }

    Label {
        text: "Downloadable fonts"
        font: root.bodyBoldFont
        color: Sh.Theme.foreground
    }

    ScrollView {
        id: fontScroll

        Layout.fillWidth: true
        Layout.fillHeight: true
        contentWidth: availableWidth
        clip: true

        ColumnLayout {
            width: fontScroll.availableWidth
            spacing: Sh.Theme.space2

            Repeater {
                model: root.fonts

                delegate: ColumnLayout {
                    required property var model

                    Layout.fillWidth: true
                    spacing: Sh.Theme.space0_5

                    RowLayout {
                        Layout.fillWidth: true
                        spacing: Sh.Theme.space2

                        ColumnLayout {
                            Layout.fillWidth: true
                            spacing: 0

                            Label {
                                text: model.label
                                font: root.bodyBoldFont
                                color: Sh.Theme.foreground
                                elide: Text.ElideRight
                                Layout.fillWidth: true
                                Layout.preferredWidth: 1
                            }

                            Label {
                                text: model.note + " \u00b7 " + model.license + " \u00b7 " + (model.size / 1.04858e+06).toFixed(1) + " MB"
                                font: root.bodyFont
                                color: Sh.Theme.mutedForeground
                                elide: Text.ElideRight
                                Layout.fillWidth: true
                                Layout.preferredWidth: 1
                            }
                        }

                        Sh.Button {
                            visible: !model.installed
                            enabled: !model.busy
                            variant: Sh.Button.Secondary
                            text: model.busy ? "Downloading\u2026" : "Download"
                            onClicked: root.fonts.download(model.id)
                        }

                        Sh.Button {
                            visible: model.installed
                            variant: model.selected ? Sh.Button.Default : Sh.Button.Outline
                            text: model.selected ? "In use" : "Use"
                            onClicked: root.fonts.select(model.id)
                        }

                        Sh.Button {
                            visible: model.installed
                            variant: Sh.Button.Ghost
                            text: "Remove"
                            onClicked: root.fonts.remove(model.id)
                        }
                    }

                    Sh.Progress {
                        Layout.fillWidth: true
                        visible: model.busy
                        value: model.progress
                    }
                }
            }
        }
    }
}
