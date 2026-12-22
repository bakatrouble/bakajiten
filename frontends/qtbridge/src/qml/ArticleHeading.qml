// Article heading block (extracted from ArticlePane): ruby
// heading or plain heading, the drag-selection tint slice, and
// the heading MouseArea (global drag selection, plain click
// clears, double-click opens the kanji dialog). `host` is the
// ArticlePane root; `flick` is its article Flickable (drag
// points map into flickable content coords); `theme` mirrors
// the host theme. The root keeps objectName "headingWrap"
// (probe findByName) and aliases the RubyLabel as
// `rubyHeading` for the pane's hover/selection measures.
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Item {
    id: headingWrap
    objectName: "headingWrap"
    property var host
    property var theme
    property var flick
    property alias rubyHeading: rubyLabel

    visible: host && host.article !== null
    Layout.fillWidth: true
    // Reserved ruby band even without furigana
    // (RubyLabel::sizeHint parity always sums
    // ruby + gap + base), so entries with and
    // without ruby keep the same block height.
    implicitHeight: Math.max(rubyHeading.implicitHeight, headingLabel.implicitHeight, bodyFm.height + 2 + headingFm.height)

    FontMetrics { id: headingFm; font: theme ? theme.headingFont : undefined }
    FontMetrics { id: bodyFm; font: theme ? theme.bodyFont : undefined }

    // Drag-selection tint slice (headingX measures
    // the selected span in either rendering).
    Rectangle {
        visible: host.localRangeFor("heading", 0).from >= 0
        x: host.headingX(Math.max(0, host.localRangeFor("heading", 0).from))
        width: host.headingX(host.localRangeFor("heading", 0).to) - x
        y: 0
        height: parent.height
        color: theme ? theme.accentColor : "transparent"
        opacity: 0.35
    }
    // Furigana heading when the backend aligned spans
    // (RubyLabel parity), plain heading otherwise.
    RubyLabel {
        id: rubyLabel
        anchors.fill: parent
        visible: host.hasRuby()
        spans: host.hasRuby() ? host.article.ruby : []
        theme: host.theme
    }
    Label {
        id: headingLabel
        color: theme ? theme.fontPrimaryColor : undefined
        visible: host.article !== null && !host.hasRuby()
        text: host.article ? host.article.heading : ""
        font: theme ? theme.headingFont : undefined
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
            var p = mapToItem(flick.contentItem, mouse.x, mouse.y)
            host.dragStartAt(p.x, p.y)
        }
        onPositionChanged: mouse => {
            if (!pressed || host.article === null)
                return
            if (!dragged && Math.abs(mouse.x - pressX) + Math.abs(mouse.y - pressY) < 8)
                return
            dragged = true
            var p = mapToItem(flick.contentItem, mouse.x, mouse.y)
            host.dragMovedTo(p.x, p.y)
        }
        onClicked: {
            if (dragged)
                dragged = false
            else
                host.clearSelection()
        }
        onDoubleClicked: {
            var h = host.article ? host.article.heading : ""
            if (h.length > 0) {
                host.clearSelection()
                host.openKanji(h)
            }
        }
    }
}
