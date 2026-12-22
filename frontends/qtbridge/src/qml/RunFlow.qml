// Article sense runs (RunLabel parity): the backend's zkanji-ordered runs (number, tag, gloss, field and meta-link runs)
// laid out wrapped, one Flow per line (a full-width spacer does
// not force a Flow break, so lines are structural). Tag runs
// carry hover tooltips; link runs look up their query on click;
// double-click opens the kanji dialog for the run's first kanji.
import QtQuick
import QtQuick.Controls
import Shadcn as Sh

Column {
    id: root
    property var runs: []
    property var kanji
    signal linkActivated(string query)
    signal openKanji(string ch)
    // Drag selection (article copy parity): presses/moves are
    // forwarded in RunFlow coords; the article pane maps them
    // into its global cross-block range (and back into this
    // sense's selFrom/selTo slice for painting).
    signal dragStarted(real x, real y)
    signal dragMoved(real x, real y)
    signal dragClicked()
    property int selFrom: -1
    property int selTo: -1
    spacing: 0

    // Split runs into visual lines at embedded newlines, then
    // into word-sized pieces within each line: a Flow wraps
    // between items but never inside one, so a whole gloss run
    // wider than the pane would overflow instead of wrapping.
    // Each piece carries `off`: its code-point offset in
    // plainText() (newline separators count one). Pieces longer
    // than 16 code points (spaceless CJK runs) hard-split so
    // they wrap anywhere instead of overflowing.
    property var lines: splitLines(runs)
    function splitLines(runs) {
        var out = [[]]
        var off = 0
        if (runs === null || runs === undefined)
            return out
        for (var i = 0; i < runs.length; i++) {
            var parts = String(runs[i].text).split("\n")
            for (var j = 0; j < parts.length; j++) {
                if (j > 0) {
                    out.push([])
                    off++
                }
                var words = parts[j].match(/[^ \t]+[ \t]*|[ \t]+/g) || []
                for (var w = 0; w < words.length; w++) {
                    var chars = Array.from(words[w])
                    for (var c = 0; c < chars.length; c += 16) {
                        var piece = chars.slice(c, c + 16).join("")
                        out[out.length - 1].push({run: runs[i], text: piece, off: off})
                        off += Array.from(piece).length
                    }
                }
            }
        }
        return out
    }

    // Tag runs render small but share the body baseline
    // (RunLabelLayout parity): the top padding compensates the
    // ascent difference so small text sits on the same line.
    FontMetrics { id: bodyMetrics; font: Qt.font({family: Sh.Theme.fontSans, pointSize: 10 * Sh.Theme.uiScale}) }
    FontMetrics { id: smallMetrics; font: Qt.font({family: Sh.Theme.fontSans, pointSize: 8 * Sh.Theme.uiScale}) }

    function inkColor(ink) {
        if (ink === "dim")
            return Sh.Theme.mutedForeground
        if (ink === "green")
            return Sh.Theme.dark ? "#81C47F" : "#2E7D32"
        if (ink === "red")
            return Sh.Theme.dark ? "#E57373" : "#C62828"
        if (ink === "link")
            return Sh.Theme.link
        return Sh.Theme.foreground
    }

    // Sense plain-text index nearest a RunFlow-local point:
    // nearest line by y, then containing (clamped) run by x,
    // then the run's own glyph measure. A drag grabs its
    // starting MouseArea, whose local coords can leave the run
    // entirely — hence the geometry walk from run-local points.
    function pointToIndex(px, py) {
        var bestLine = -1
        var bestDist = 0
        for (var l = 0; l < lineRepeater.count; l++) {
            var flow = lineRepeater.itemAt(l)
            if (flow === null)
                continue
            var fo = flow.mapToItem(root, 0, 0)
            if (py >= fo.y && py < fo.y + flow.height) {
                bestLine = l
                break
            }
            var d = Math.abs(py - (fo.y + flow.height / 2))
            if (bestLine < 0 || d < bestDist) {
                bestDist = d
                bestLine = l
            }
        }
        if (bestLine < 0)
            return 0
        var flow2 = lineRepeater.itemAt(bestLine)
        if (flow2 === null || flow2.runs.count === 0)
            return 0
        var pick = -1
        var firstX = 0
        var lastEnd = 0
        for (var r = 0; r < flow2.runs.count; r++) {
            var item = flow2.runs.itemAt(r)
            if (item === null)
                continue
            var o = item.mapToItem(root, 0, 0)
            if (r === 0)
                firstX = o.x
            lastEnd = o.x + item.width
            if (px >= o.x && px < o.x + item.width) {
                pick = r
                break
            }
        }
        if (pick < 0)
            pick = px < firstX ? 0 : flow2.runs.count - 1
        var chosen = flow2.runs.itemAt(pick)
        var co = chosen.mapToItem(root, 0, 0)
        return chosen.partOff + chosen.indexAtLocal(px - co.x)
    }

    function firstKanjiOf(text) {
        if (root.kanji === null || root.kanji === undefined)
            return ""
        try {
            return root.kanji.first_kanji(text || "")
        } catch (e) {
            return ""
        }
    }

    // Plain sense text for copying: all runs concatenated.
    function plainText() {
        var out = ""
        if (runs === null || runs === undefined)
            return out
        for (var i = 0; i < runs.length; i++)
            out += runs[i].text
        return out
    }

    // Tag tooltips (RunLabel parity): attached ToolTips only fire
    // on interactive Controls, so the tip is a managed popup with
    // the single global show delay (200 ms), positioned in overlay
    // coordinates (never clipped by the article flickable).
    ToolTip {
        id: tagTip
        parent: Overlay.overlay
        visible: false
    }
    Timer {
        id: tipShowTimer
        interval: 200
        onTriggered: tagTip.visible = true
    }
    function hideTip() {
        tipShowTimer.stop()
        tagTip.visible = false
    }
    function tipHover(seg, hovering, item, mx, my) {
        tipShowTimer.stop()
        tagTip.visible = false
        if (!hovering || (seg.tip || "") === "")
            return
        var p = item.mapToItem(Overlay.overlay, mx, my)
        tagTip.x = p.x
        tagTip.y = p.y + 18
        tagTip.text = seg.tip
        tipShowTimer.restart()
    }

    Repeater {
        id: lineRepeater
        model: root.lines
        delegate: Flow {
            required property var modelData
            property alias runs: runRepeater
            width: root.width
            Repeater {
                id: runRepeater
                model: modelData
                delegate: Item {
                    required property var modelData
                    property int partOff: modelData.off
                    width: runLabel.implicitWidth
                    height: runLabel.implicitHeight
                    FontMetrics { id: runFm; font: runLabel.font }
                    function indexAtLocal(x) {
                        var chars = Array.from(modelData.text)
                        var acc = 0
                        for (var i = 0; i < chars.length; i++) {
                            var w = runFm.advanceWidth(chars[i])
                            if (x < acc + w / 2)
                                return i
                            acc += w
                        }
                        return chars.length
                    }
                    function xForLocalIndex(i) {
                        if (i <= 0)
                            return 0
                        return runFm.advanceWidth(Array.from(modelData.text).slice(0, i).join(""))
                    }
                    // Drag-selection highlight for this run's slice
                    // of selFrom..selTo (behind the glyphs).
                    Rectangle {
                        visible: root.selFrom >= 0 && root.selTo > root.selFrom
                                 && root.selTo > parent.partOff
                                 && root.selFrom < parent.partOff + Array.from(modelData.text).length
                        x: parent.xForLocalIndex(Math.max(0, root.selFrom - parent.partOff))
                        width: parent.xForLocalIndex(Math.min(Array.from(modelData.text).length, root.selTo - parent.partOff)) - x
                        y: 0
                        height: parent.height
                        color: Sh.Theme.primary
                        opacity: 0.35
                    }
                    Label {
                        id: runLabel
                        text: modelData.text
                        font: Qt.font({family: Sh.Theme.fontSans, pointSize: (modelData.run.small ? 8 : 10) * Sh.Theme.uiScale, bold: modelData.run.bold, underline: modelData.run.href !== ""})
                        topPadding: modelData.run.small ? Math.max(0, bodyMetrics.ascent - smallMetrics.ascent) : 0
                        color: root.inkColor(modelData.run.ink)
                    }
                    MouseArea {
                        id: runMouse
                        anchors.fill: parent
                        hoverEnabled: true
                        // The flickable must not steal the drag
                        // (selection would die mid-drag).
                        preventStealing: true
                        cursorShape: modelData.run.href !== "" ? Qt.PointingHandCursor : Qt.IBeamCursor
                        // Substring drag-select: a drag past
                        // threshold forwards RunFlow-coord points to
                        // the article pane's global range (spans
                        // blocks); plain clicks still follow links
                        // and clear the selection.
                        property real pressX: 0
                        property real pressY: 0
                        property bool dragged: false
                        onPressed: mouse => {
                            pressX = mouse.x
                            pressY = mouse.y
                            dragged = false
                            var rp = runMouse.mapToItem(root, mouse.x, mouse.y)
                            root.dragStarted(rp.x, rp.y)
                            // Press dismisses any showing tip (the
                            // next hover re-arms it).
                            root.hideTip()
                        }
                        onPositionChanged: mouse => {
                            // Still hovering (no button): keep the
                            // tag tip tracking the run under the
                            // cursor; the timer only fires after a
                            // 200 ms pause.
                            if (!pressed) {
                                if (containsMouse)
                                    root.tipHover(modelData.run, true, runMouse, mouse.x, mouse.y)
                                return
                            }
                            if (!dragged && Math.abs(mouse.x - pressX) + Math.abs(mouse.y - pressY) < 8)
                                return
                            dragged = true
                            var cp = runMouse.mapToItem(root, mouse.x, mouse.y)
                            root.dragMoved(cp.x, cp.y)
                        }
                        onContainsMouseChanged: root.tipHover(modelData.run, containsMouse, runMouse, mouseX, mouseY)
                        onClicked: {
                            if (dragged) {
                                dragged = false
                                return
                            }
                            if (modelData.run.href !== "")
                                root.linkActivated(modelData.run.href)
                            root.dragClicked()
                        }
                        onDoubleClicked: {
                            var k = root.firstKanjiOf(modelData.text)
                            if (k !== "")
                                root.openKanji(k)
                        }
                    }
                }
            }
        }
    }
}
