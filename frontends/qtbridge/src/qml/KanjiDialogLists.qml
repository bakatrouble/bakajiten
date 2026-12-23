// Parts / Part of strips for the kanji dialog: accordion
// sections holding the candidate strips, extracted from
// KanjiDialog. The host window owns the height bump on
// expand, the shared hover card, and re-opening for an
// accepted kanji, all reached through the signals below.
import QtQuick
import QtQuick.Layouts
import Shadcn as Sh

Sh.Accordion {
    id: root

    property var kanji
    property var info

    property alias partsItem: partsAccordionItem
    property alias partsModel: partsStrip
    property alias partOfModel: partOfStrip

    signal kanjiRequested(string text)
    signal hideHoverRequested
    signal stripToggled(bool expanded)

    Sh.AccordionItem {
        id: partsAccordionItem
        title: "Parts"
        onExpandedChanged: root.stripToggled(expanded)
        CandidateStrip {
            id: partsStrip
            objectName: "partsStrip"
            Layout.fillWidth: true
            Layout.preferredHeight: 44
            model: root.info ? root.info.parts : []
            onAccepted: text => root.kanjiRequested(text)
            onPressed: root.hideHoverRequested()
            onContentMoved: root.hideHoverRequested()
        }
    }
    Sh.AccordionItem {
        id: partOfAccordionItem
        title: "Part of"
        last: true
        onExpandedChanged: root.stripToggled(expanded)
        CandidateStrip {
            id: partOfStrip
            objectName: "partOfStrip"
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
}
