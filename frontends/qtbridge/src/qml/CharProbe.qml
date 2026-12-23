// Exact-character hit test for Text/TextEdit items (wrapped
// labels): resolves the character under a label-local point
// and returns it only when it is a kanji.
import QtQuick

QtObject {
    // KanjiBackend (first_kanji).
    property var kanji

    function kanjiAt(label, p) {
        if (kanji === null || kanji === undefined)
            return ""
        const t = label.text
        const b = label.positionAt(p.x, p.y)
        for (const i of [b, b - 1]) {
            if (i < 0 || i >= t.length)
                continue
            const r = label.positionToRectangle(i)
            if (p.x >= r.x && p.x < r.x + r.width && p.y >= r.y && p.y < r.y + r.height) {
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
