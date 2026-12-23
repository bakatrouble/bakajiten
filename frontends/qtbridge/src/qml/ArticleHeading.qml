// Article heading block (extracted from ArticlePane): ruby
// heading or plain heading, the drag-selection tint slice, and
// the heading MouseArea (global drag selection, plain click
// clears, double-click opens the kanji dialog). `host` is the
// ArticlePane root; `flick` is its article Flickable (drag
// points map into flickable content coords); The root keeps objectName "headingWrap"
// (probe findByName) and aliases the RubyLabel as
// `rubyHeading` for the pane's hover/selection measures.
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Shadcn as Sh

Item {
    id: headingWrap
    objectName: "headingWrap"
    property var host
    property var flick
    property alias rubyHeading: rubyLabel
    property alias plainHeading: headingLabel

    visible: host && host.article !== null
    Layout.fillWidth: true
    // Reserved ruby band even without furigana
    // (RubyLabel::sizeHint parity always sums
    // ruby + gap + base), so entries with and
    // without ruby keep the same block height.
    implicitHeight: Math.max(rubyHeading.implicitHeight, headingLabel.implicitHeight, bodyFm.height + 2 + headingFm.height)

    FontMetrics {
        id: headingFm
        font: Qt.font({
            family: Sh.Theme.fontSans,
            pointSize: 20 * Sh.Theme.uiScale,
            bold: true
        })
    }
    FontMetrics {
        id: bodyFm
        font: Qt.font({
            family: Sh.Theme.fontSans,
            pointSize: 10 * Sh.Theme.uiScale
        })
    }

    // Drag-selection tint slice (headingX measures
    // the selected span in either rendering).
    Rectangle {
        visible: host.localRangeFor("heading", 0).from >= 0
        x: host.headingX(Math.max(0, host.localRangeFor("heading", 0).from))
        width: host.headingX(host.localRangeFor("heading", 0).to) - x
        y: 0
        height: parent.height
        color: Sh.Theme.primary
        opacity: 0.35
    }
    // Furigana heading when the backend aligned spans
    // (RubyLabel parity), plain heading otherwise.
    RubyLabel {
        id: rubyLabel
        anchors.fill: parent
        visible: host.hasRuby()
        spans: host.hasRuby() ? host.article.ruby : []
    }
    Label {
        id: headingLabel
        color: Sh.Theme.foreground
        visible: host.article !== null && !host.hasRuby()
        text: host.article ? host.article.heading : ""
        font: Qt.font({
            family: Sh.Theme.fontSans,
            pointSize: 20 * Sh.Theme.uiScale,
            bold: true
        })
        // Sit at the base line (below the reserved
        // ruby band) so plain headings align with
        // ruby ones.
        y: bodyFm.height + 2
    }
    // Heading selection (copy parity): a drag past
    // threshold selects through the global range
    // (spans blocks); plain click clears;
    // double-click still opens the kanji dialog.
    MouseArea {
        anchors.fill: parent
        cursorShape: Qt.IBeamCursor
        // The flickable must not steal the drag
        // (selection would die mid-drag, flakily
        // by direction/speed).
        preventStealing: true
        property real pressX: 0
        property real pressY: 0
        property bool dragged: false
        onPressed: mouse => {
            pressX = mouse.x
            pressY = mouse.y
            dragged = false
            let p = mapToItem(flick.contentItem, mouse.x, mouse.y)
            host.dragStartAt(p.x, p.y)
        }
        onPositionChanged: mouse => {
            if (!pressed || host.article === null)
                return
            if (!dragged && Math.abs(mouse.x - pressX) + Math.abs(mouse.y - pressY) < 8)
                return
            dragged = true
            let p = mapToItem(flick.contentItem, mouse.x, mouse.y)
            host.dragMovedTo(p.x, p.y)
        }
        onClicked: {
            if (dragged)
                dragged = false
            else
                host.clearSelection()
        }
        onDoubleClicked: mouse => {
            let k = host.kanjiAtGlobal(mapToGlobal(mouse.x, mouse.y))
            if (k !== "") {
                host.clearSelection()
                host.openKanji(k)
            }
        }
    }
}
