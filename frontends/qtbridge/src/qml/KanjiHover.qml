// Window-level kanji hover (KanjiHover parity): one shared card
// per top-level window, driven by global hover moves. Each move
// resolves the widget under the cursor across the registered
// surfaces (front-to-back) and the character under the point, then
// shows the one shared card. Press, scroll and leave hide.
//
// Surfaces implement `kanjiAtGlobal(gpos) -> string` (global point
// in, single character or empty out) and emit `contentMoved()` when
// their content glides under a static cursor. A surface may also
// implement `blocksAtGlobal(gpos) -> bool`: a point it blocks
// resolves empty without falling through to surfaces behind it
// (overlays covering the table must not leak hover to it).
import QtQuick

// Controller only: never paints, never lays out.
Item {
    id: root
    visible: false

    // Front-to-back surfaces, each with kanjiAtGlobal(gpos).
    property var surfaces: []
    property var card: null
    property string lastChar: ""
    property string pendingChar: ""
    // Global screen point (all forwarding handlers resolve in
    // global coordinates already).
    property var pendingPos: null

    // Global hover point in: widget under cursor, then character
    // under cursor (KanjiHover::eventFilter MouseMove parity).
    function resolve(g) {
        let ch = ""
        for (let i = 0; i < surfaces.length; i++) {
            let s = surfaces[i]
            if (s === null || s === undefined)
                continue
            try {
                ch = s.kanjiAtGlobal(g) || ""
                if (ch === "" && s.blocksAtGlobal && s.blocksAtGlobal(g))
                    break
            } catch (e) {
                ch = ""
            }
            if (ch !== "")
                break
        }
        if (ch === lastChar) {
            // Track the latest point within the glyph so the
            // pending card anchors at the resting position, not
            // the entry point (bigger article glyphs made the
            // offset vary by surface). Already-shown cards are
            // unaffected: showFor only fires from showTimer.
            if (ch !== "")
                pendingPos = {
                    x: g.x,
                    y: g.y
                }
            return
        }
        // Non-kanji under the cursor (kana/latin/digit in a cell):
        // drop any card at once instead of leaving it up through
        // the grace period while the user hovers non-kanji text.
        if (ch !== "" && card !== null && !card.isKanji(ch)) {
            hideNow()
            return
        }
        lastChar = ch
        if (ch === "") {
            showTimer.stop()
            hideTimer.restart()
            return
        }
        hideTimer.stop()
        pendingChar = ch
        pendingPos = {
            x: g.x,
            y: g.y
        }
        showTimer.restart()
    }

    // Press hides (drag-select must not trail a card), like the
    // Widgets press branch; the next move re-shows.
    function hideNow() {
        lastChar = ""
        pendingChar = ""
        showTimer.stop()
        hideTimer.stop()
        if (card !== null)
            card.close()
    }

    // Leave / deactivate: grace-dismiss, never a phantom card.
    function leftWindow() {
        hideNow()
    }

    Timer {
        id: showTimer
        interval: 200
        onTriggered: {
            if (root.card === null || root.pendingChar === "" || root.pendingPos === null)
                return
            root.card.showFor(root.pendingChar, root.pendingPos.x + 12, root.pendingPos.y + 12)
        }
    }
    Timer {
        id: hideTimer
        interval: 400
        onTriggered: {
            if (root.card !== null)
                root.card.close()
        }
    }
}
