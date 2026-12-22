// Parts / Part of strips for the kanji dialog: the two toggle
// checkboxes and their candidate strips, extracted from
// KanjiDialog. The host window owns the height bump on toggle,
// the shared hover card, and re-opening for an accepted kanji,
// all reached through the signals below.
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Shadcn as Sh

ColumnLayout {
    id: root

    property var kanji
    property var info

    property alias partsCheck: partsCheckItem
    property alias partsModel: partsStrip
    property alias partOfModel: partOfStrip

    signal kanjiRequested(string text)
    signal hideHoverRequested()
    signal stripToggled(bool checked)

    Sh.Checkbox {
        id: partsCheckItem
        text: "Parts"
        checked: false
        onCheckedChanged: root.stripToggled(checked)
    }
    CandidateStrip {
        id: partsStrip
        visible: partsCheckItem.checked
        Layout.fillWidth: true
        Layout.preferredHeight: 44
        model: root.info ? root.info.parts : []
        onAccepted: text => root.kanjiRequested(text)
        onPressed: root.hideHoverRequested()
        onContentMoved: root.hideHoverRequested()
    }
    Sh.Checkbox {
        id: partOfCheckItem
        text: "Part of"
        checked: false
        onCheckedChanged: root.stripToggled(checked)
    }
    CandidateStrip {
        id: partOfStrip
        visible: partOfCheckItem.checked
        Layout.fillWidth: true
        Layout.preferredHeight: 44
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
