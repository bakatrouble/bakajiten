// Parts / Part of strips for the kanji dialog: the two toggle
// checkboxes and their candidate strips, extracted from
// KanjiDialog. The host window owns the height bump on toggle,
// the shared hover card, and re-opening for an accepted kanji,
// all reached through the signals below.
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

ColumnLayout {
    id: root

    property var kanji
    property var info
    property var theme

    property alias partsCheck: partsCheckItem
    property alias partsModel: partsStrip
    property alias partOfModel: partOfStrip

    signal kanjiRequested(string text)
    signal hideHoverRequested()
    signal stripToggled(bool checked)

    CheckBox {
        id: partsCheckItem
        text: "Parts"
        checked: false
        font: theme ? theme.bodyFont : undefined
        onCheckedChanged: root.stripToggled(checked)
        indicator: Rectangle {
            implicitWidth: 16
            implicitHeight: 16
            radius: 3
            x: parent.leftPadding
            y: parent.height / 2 - height / 2
            color: parent.checked ? (theme ? theme.accentColor : "transparent") : (theme ? theme.backgroundSecondary : "transparent")
            border.width: theme ? theme.borderWidth : 1
            border.color: theme ? theme.strokeColor : "transparent"
            Text {
                anchors.centerIn: parent
                visible: parent.parent.checked
                text: "✓"
                color: theme ? theme.whiteColor : "white"
                font.pixelSize: 12
            }
        }
        contentItem: Text {
            text: parent.text
            font: theme ? theme.bodyFont : undefined
            color: theme ? theme.fontPrimaryColor : undefined
            verticalAlignment: Text.AlignVCenter
            leftPadding: parent.indicator.width + 8
        }
    }
    CandidateStrip {
        id: partsStrip
        visible: partsCheckItem.checked
        Layout.fillWidth: true
        Layout.preferredHeight: 44
        theme: root.theme
        model: root.info ? root.info.parts : []
        onAccepted: text => root.kanjiRequested(text)
        onPressed: root.hideHoverRequested()
        onContentMoved: root.hideHoverRequested()
    }
    CheckBox {
        id: partOfCheckItem
        text: "Part of"
        checked: false
        font: theme ? theme.bodyFont : undefined
        onCheckedChanged: root.stripToggled(checked)
        indicator: Rectangle {
            implicitWidth: 16
            implicitHeight: 16
            radius: 3
            x: parent.leftPadding
            y: parent.height / 2 - height / 2
            color: parent.checked ? (theme ? theme.accentColor : "transparent") : (theme ? theme.backgroundSecondary : "transparent")
            border.width: theme ? theme.borderWidth : 1
            border.color: theme ? theme.strokeColor : "transparent"
            Text {
                anchors.centerIn: parent
                visible: parent.parent.checked
                text: "✓"
                color: theme ? theme.whiteColor : "white"
                font.pixelSize: 12
            }
        }
        contentItem: Text {
            text: parent.text
            font: theme ? theme.bodyFont : undefined
            color: theme ? theme.fontPrimaryColor : undefined
            verticalAlignment: Text.AlignVCenter
            leftPadding: parent.indicator.width + 8
        }
    }
    CandidateStrip {
        id: partOfStrip
        visible: partOfCheckItem.checked
        Layout.fillWidth: true
        Layout.preferredHeight: 44
        theme: root.theme
        function refresh() {
            if (root.kanji.character !== "")
                model = root.kanji.part_of(root.kanji.character)
            else
                model = []
        }
        onAccepted: text => root.kanjiRequested(text)
        onPressed: root.hideHoverRequested()
        onContentMoved: root.hideHoverRequested()
    }
}
