// Article pane (ArticleView + ArticleRuns + RubyLabel):
// heading with furigana ruby, badges, one block per sense,
// other forms, in ArticleHeading/ArticleSenseBlock/
// ArticleBadges/ArticleReading/ArticleForms. The Article
// QObject comes from DictionaryBackend.article_for.
// Selection chrome: empty until a row is picked (placeholder
// text), the card slides in/out at the right edge on
// rowSelected/close (data held until the exit slide ends).
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtQuick.Effects
import Shadcn as Sh

Item {
    id: root
    clip: true // slides clip at the slot's right edge
    signal openKanji(string ch)
    signal linkRequested(string text)
    // KanjiHover contract: content glided under a static cursor.
    signal contentMoved()
    // Close button: DictionaryView clears row + article.
    signal closeRequested()
    property var kanji
    property var shaper
    property var article: null
    // Selection gate: no row -> no article, placeholder instead.
    property bool hasArticle: root.article !== null
    // shown = parked at x 4, hidden = off the right edge; the
    // data outlives the exit slide (see clearArticle).
    property bool cardShown: false

    states: [
        State {
            name: "shown"
            when: root.cardShown
            PropertyChanges { target: paneBody; x: 4 }
        },
        State {
            name: "hidden"
            when: !root.cardShown
            PropertyChanges { target: paneBody; x: root.width }
        }
    ]
    transitions: [
        Transition {
            from: "hidden"; to: "shown"
            NumberAnimation { properties: "x"; duration: 200; easing.type: Easing.OutCubic }
        },
        Transition {
            from: "shown"; to: "hidden"
            NumberAnimation { properties: "x"; duration: 200; easing.type: Easing.InCubic }
        }
    ]
    // One frame for the overlay to reach shown width (the
    // hidden x binding tracks root.width meanwhile) first.
    Timer {
        id: slideInPrep; interval: 16; repeat: false
        onTriggered: root.cardShown = true
    }
    // Exit-slide length: clear only once the card has left,
    // unless a new row re-showed a card in the meantime.
    Timer {
        id: hideTimer; interval: 200; repeat: false
        onTriggered: {
            if (!root.cardShown) {
                root.article = null; root.segments = []; root.plainAll = ""
            }
        }
    }
    function ink() { return Sh.Theme.foreground.toString() }

    // Global drag selection spanning blocks (copy parity):
    // one plain-text range over heading/reading/senses/forms
    // drives every block's tint, the reading TextEdit, and
    // the hidden copy bin (real clipboard needs a focused
    // TextEdit with a selection). Badges are not segments.
    TextEdit {
        id: copyBin; objectName: "copyBin"
        width: 0; height: 0; opacity: 0; readOnly: true
    }
    // Global range (code-point indices into plainAll; -1 =
    // none) and its segment map [{kind,n,pos,start,end}].
    property int selFrom: -1
    property int selTo: -1
    property int dragAnchor: -1
    property var segments: []
    property string plainAll: ""
    FontMetrics { id: headingFm; font: Qt.font({family: Sh.Theme.fontSans, pointSize: 20 * Sh.Theme.uiScale, bold: true}) }
    FontMetrics { id: bodyFm; font: Qt.font({family: Sh.Theme.fontSans, pointSize: 10 * Sh.Theme.uiScale}) }

    // Nearest boundary index for x in a plain single-font string.
    function indexAtX(text, x, fm) {
        if (fm === undefined || fm === null)
            return 0
        var chars = Array.from(text || ""), acc = 0
        for (var i = 0; i < chars.length; i++) {
            var w = fm.advanceWidth(chars[i])
            if (x < acc + w / 2)
                return i
            acc += w
        }
        return chars.length
    }
    function xForIndex(text, idx, fm) {
        if (idx <= 0 || fm === undefined || fm === null)
            return 0
        return fm.advanceWidth(Array.from(text || "").slice(0, idx).join(""))
    }
    function headingIndexAt(x) {
        return root.hasRuby() ? headingComp.rubyHeading.indexAt(x)
                              : root.indexAtX(root.article ? root.article.heading : "", x, headingFm)
    }
    function headingX(idx) {
        return root.hasRuby() ? headingComp.rubyHeading.xForIndex(idx)
                              : root.xForIndex(root.article ? root.article.heading : "", idx, headingFm)
    }
    function segByKind(kind, n) {
        for (var i = 0; i < segments.length; i++)
            if (segments[i].kind === kind && (kind !== "sense" || segments[i].n === n))
                return segments[i]
        return null
    }
    // Block-local slice of the global range ({from,to} or -1s).
    function localRangeFor(kind, n) {
        var none = {from: -1, to: -1}
        if (selTo <= selFrom)
            return none
        var seg = segByKind(kind, n)
        if (seg === null)
            return none
        var f = Math.max(selFrom, seg.start), t = Math.min(selTo, seg.end)
        return t <= f ? none : {from: f - seg.start, to: t - seg.start}
    }
    function segItem(seg) {
        if (seg.kind === "heading")
            return headingComp
        if (seg.kind === "reading")
            return readComp
        if (seg.kind === "forms")
            return formsComp.formsWrap
        if (seg.kind === "sense")
            return senseRepeater.itemAt(seg.pos)
        return null
    }
    function segIndexAt(seg, p) {
        if (seg.kind === "heading")
            return headingIndexAt(p.x)
        if (seg.kind === "reading")
            return readingIndexAt(p.x, p.y)
        if (seg.kind === "forms")
            return indexAtX(formsComp.formsLabel.text, p.x, bodyFm)
        if (seg.kind === "sense") {
            var d = senseRepeater.itemAt(seg.pos)
            return d !== null ? d.pointToIndex(p.x, p.y) : 0
        }
        return 0
    }
    // Global index nearest a flickable-content point:
    // containing segment, else nearest by vertical distance.
    function globalIndexAt(cx, cy) {
        if (segments.length === 0)
            return 0
        var best = null, bestD = 0, bestItem = null
        for (var i = 0; i < segments.length; i++) {
            var seg = segments[i], item = segItem(seg)
            if (item === null)
                continue
            var o = item.mapToItem(articleFlick.contentItem, 0, 0)
            var d = cy < o.y ? o.y - cy : (cy >= o.y + item.height ? cy - (o.y + item.height) : 0)
            if (best === null || d < bestD) {
                best = seg; bestD = d; bestItem = item
                if (d === 0)
                    break
            }
        }
        if (best === null)
            return 0
        var p = bestItem.mapFromItem(articleFlick.contentItem, cx, cy)
        return best.start + segIndexAt(best, p)
    }
    function readingIndexAt(mx, my) {
        // positionAt outside the ink returns the far index,
        // so clamp on the content geometry first.
        var label = readComp.readingLabel
        if (mx <= 0)
            return 0
        if (mx >= label.contentWidth)
            return label.length
        var p = label.positionAt(mx, my)
        if (p < 0)
            p = mx < label.contentWidth / 2 ? 0 : label.length
        return Math.max(0, Math.min(label.length, p))
    }
    function syncReading() {
        var r = localRangeFor("reading", 0), label = readComp.readingLabel
        if (r.from < 0)
            label.deselect()
        else
            label.select(r.from, r.to)
    }
    function setSelectionGlobal(from, to) {
        if (from < 0 || to <= from) {
            clearSelection()
            return
        }
        selFrom = from; selTo = to
        var text = Array.from(plainAll).slice(from, to).join("")
        if (text !== "") {
            copyBin.text = text; copyBin.selectAll(); copyBin.forceActiveFocus()
        }
        syncReading()
    }
    function dragStartAt(cx, cy) { dragAnchor = globalIndexAt(cx, cy) }
    function dragMovedTo(cx, cy) {
        if (dragAnchor < 0)
            dragAnchor = globalIndexAt(cx, cy)
        var cur = globalIndexAt(cx, cy)
        var from = Math.min(dragAnchor, cur), to = Math.max(dragAnchor, cur)
        if (to <= from) {
            // Collapsed onto the anchor: clear the paint
            // but KEEP the anchor, or no drag accumulates.
            selFrom = -1; selTo = -1; copyBin.deselect(); syncReading()
            return
        }
        setSelectionGlobal(from, to)
    }
    function clearSelection() {
        copyBin.deselect()
        selFrom = -1; selTo = -1; dragAnchor = -1
        readComp.readingLabel.deselect()
    }
    function showArticle(newArticle) {
        clearSelection()
        article = (newArticle && newArticle.heading !== "") ? newArticle : null
        segments = article !== null ? article.segments : []
        plainAll = article !== null ? article.plainAll : ""
        if (article === null) {
            cardShown = false
            return
        }
        // Already shown (row switch): swap in place. From
        // hidden: slide in once the overlay has sized up.
        if (!cardShown)
            slideInPrep.restart()
    }
    function clearArticle() {
        clearSelection(); cardShown = false; slideInPrep.stop()
        // Keep the article (overlay up) until the exit
        // slide finishes; hideTimer then clears both.
        if (article !== null)
            hideTimer.restart()
    }
    function hasRuby() { return root.article !== null && root.article.ruby.length > 0 }

    // Event guard: the pane overlays the (full-width) table,
    // so presses/drags/hover on pane areas no inner item
    // accepts must die here instead of reaching covered
    // cells. Below paneBody: inner controls keep their
    // events, the guard catches only what they let through.
    MouseArea {
        anchors.fill: parent; acceptedButtons: Qt.AllButtons; hoverEnabled: true
        // Wheel over guard-only areas (card margins, empty
        // pane): swallow so the covered table never scrolls.
        onWheel: wheel => { wheel.accepted = true }
    }
    // Wheel guard at the root: when the article cannot scroll
    // (or is at its bound) the flickable declines the wheel —
    // swallow it here so it never reaches the covered table.
    // A scrollable article accepts first (descendants run
    // before ancestors). Acceptance must be explicit:
    // handler events propagate while unaccepted.
    WheelHandler {
        acceptedDevices: PointerDevice.Mouse
        onWheel: wheel => { wheel.accepted = true }
    }
    // Soft drop shadow (RecognizerPanel parity).
    MultiEffect {
        anchors.fill: paneBody; source: paneBody; visible: paneBody.visible
        shadowEnabled: true; shadowColor: Qt.rgba(0, 0, 0, 0.55); shadowBlur: 0.8
        shadowHorizontalOffset: 2; shadowVerticalOffset: 3
    }

    Rectangle {
        id: paneBody
        x: 4; y: 4; width: parent.width - 8; height: parent.height - 8
        color: Sh.Theme.background
        border.width: 1
        border.color: Sh.Theme.border
        radius: Sh.Theme.radius
        // Hidden by default: chrome only once a row is picked;
        // the card slides (root states) instead of fading.
        visible: root.article !== null

        ColumnLayout {
            anchors.fill: parent; anchors.margins: 8; spacing: 6
            Flickable {
                id: articleFlick
                Layout.fillWidth: true; Layout.fillHeight: true
                clip: true // never paint past the pane edge
                boundsBehavior: Flickable.StopAtBounds
                contentWidth: width; contentHeight: articleCol.implicitHeight
                onContentYChanged: {
                    // Gliding under a static cursor drops run tips.
                    for (var j = 0; j < senseRepeater.count; j++) {
                        var d = senseRepeater.itemAt(j)
                        if (d !== null) {
                            try { d.hideTip() } catch (e) {}
                        }
                    }
                    contentMoved()
                }
                ScrollBar.vertical: ScrollBar {}
                ColumnLayout {
                    id: articleCol; width: articleFlick.width; spacing: 6

                    ArticleHeading { id: headingComp; host: root; flick: articleFlick }
                    ArticleReading { id: readComp; host: root; flick: articleFlick }
                    ArticleBadges { host: root }
                    // Senses render from widget runs (RunLabel
                    // parity) via ArticleSenseBlock delegates.
                    Repeater {
                        id: senseRepeater
                        model: root.article ? root.article.senses : []
                        delegate: ArticleSenseBlock { host: root; flick: articleFlick }
                    }
                    ArticleForms { id: formsComp; host: root; flick: articleFlick }
                }
            }
        }
        // Floating close (no header bar): pinned top-right.
        Sh.Button {
            anchors.top: parent.top; anchors.right: parent.right
            anchors.topMargin: 8; anchors.rightMargin: 8
            implicitWidth: 40; implicitHeight: 40
            variant: Sh.Button.Ghost
            size: Sh.Button.IconLg
            iconName: root.shaper ? root.shaper.icon("close", root.ink()) : ""
            ToolTip.text: "Close article"; ToolTip.visible: hovered
            onClicked: root.closeRequested()
        }
    }
    // Bare empty state: no chrome until a row is picked.
    Label {
        anchors.fill: parent; anchors.margins: 12
        verticalAlignment: Text.AlignVCenter
        opacity: root.hasArticle ? 0 : 1; visible: opacity > 0
        Behavior on opacity { NumberAnimation { duration: 150 } }
        text: "Select a row to read the article."
        font: Qt.font({family: Sh.Theme.fontSans, pointSize: 10 * Sh.Theme.uiScale})
        color: Sh.Theme.mutedForeground
        wrapMode: Text.Wrap
    }

    function firstKanjiOf(text) {
        if (root.kanji === null || root.kanji === undefined)
            return ""
        try { return root.kanji.first_kanji(text || "") } catch (e) { return "" }
    }
    function inside(item, g) {
        if (item === null || item === undefined || !item.visible)
            return null
        var p = item.mapFromGlobal(g.x, g.y)
        if (p.x < 0 || p.y < 0 || p.x >= item.width || p.y >= item.height)
            return null
        return p
    }
    // Hover block (KanjiHover contract): a point inside the
    // pane must never resolve through to the covered cells.
    function blocksAtGlobal(g) { return inside(root, g) !== null }
    // Character under a global point (ArticleView parity):
    // the ruby heading resolves its precise span character;
    // wrapped labels resolve to the first kanji of their text.
    function kanjiAtGlobal(g) {
        var p = inside(headingComp.rubyHeading, g)
        if (p !== null && root.hasRuby()) {
            var c = ""
            try { c = headingComp.rubyHeading.charAt(p.x) } catch (e) {}
            if (c !== "")
                return c
        }
        var labels = [readComp.readingLabel, formsComp.formsLabel]
        for (var i = 0; i < labels.length; i++) {
            if (inside(labels[i], g) !== null) {
                var k = firstKanjiOf(labels[i].text)
                if (k !== "")
                    return k
            }
        }
        for (var j = 0; j < senseRepeater.count; j++) {
            var d = senseRepeater.itemAt(j)
            if (d === null)
                continue
            if (inside(d, g) !== null) {
                var gk = ""
                try { gk = firstKanjiOf(d.glossText) } catch (e) {}
                if (gk !== "")
                    return gk
            }
        }
        return ""
    }
}
