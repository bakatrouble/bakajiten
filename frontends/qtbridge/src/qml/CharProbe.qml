// Exact-character hit test for Text/TextEdit items (wrapped
// labels): resolves the character under a label-local point
// and returns it only when it is a kanji.
import QtQuick

QtObject {
    // KanjiBackend (first_kanji).
    property var kanji

    // Caret index nearest a label-local point. positionAt past
    // the ink returns the far index, so single lines clamp on the
    // content width first.
    function indexAt(label, mx, my) {
        if (label.lineCount <= 1) {
            if (mx <= 0)
                return 0
            if (mx >= label.contentWidth)
                return label.length
        }
        let p = label.positionAt(mx, my)
        if (p < 0)
            p = mx < label.contentWidth / 2 ? 0 : label.length
        return Math.max(0, Math.min(label.length, p))
    }

    function kanjiAt(label, p) {
        if (kanji === null || kanji === undefined)
            return ""
        const t = label.text
        const b = label.positionAt(p.x, p.y)
        for (const i of [b, b - 1]) {
            if (i < 0 || i >= t.length)
                continue
            // positionToRectangle is a zero-width caret box: the
            // character spans from its caret to the next one
            // (to the label edge when it ends a wrapped line).
            const n = t.codePointAt(i) > 0xFFFF ? 2 : 1
            const r = label.positionToRectangle(i)
            const nx = label.positionToRectangle(i + n)
            const right = Math.abs(nx.y - r.y) < 1 ? nx.x : label.width
            if (p.x >= r.x && p.x < right && p.y >= r.y && p.y < r.y + r.height) {
                try {
                    return kanji.first_kanji(String.fromCodePoint(t.codePointAt(i)))
                } catch (e) {
                    return ""
                }
            }
        }
        return ""
    }
}
