// One article sense block (extracted from ArticlePane's
// Repeater delegate): a RunFlow over the sense's runs with
// the pane's global drag-selection slice. `host` is the
// ArticlePane root (theme/kanji mirror through it, link and
// kanji signals are re-emitted on it exactly as the inline
// delegate did); `flick` is the pane's article Flickable, so
// drag points map into flickable content coords. `glossText`
// is kept for the pane's hover resolution (first kanji).
import QtQuick
import QtQuick.Layouts

RunFlow {
    id: block
    required property var modelData
    property var host
    property var flick
    property string glossText: modelData.glosses

    Layout.fillWidth: true
    runs: modelData.runs
    theme: host.theme
    kanji: host.kanji
    onLinkActivated: query => host.linkRequested(query)
    onOpenKanji: ch => { host.clearSelection(); host.openKanji(ch) }
    selFrom: host.localRangeFor("sense", modelData.n).from
    selTo: host.localRangeFor("sense", modelData.n).to
    onDragStarted: (x, y) => {
        var p = mapToItem(flick.contentItem, x, y)
        host.dragStartAt(p.x, p.y)
    }
    onDragMoved: (x, y) => {
        var p = mapToItem(flick.contentItem, x, y)
        host.dragMovedTo(p.x, p.y)
    }
    onDragClicked: host.clearSelection()
}
