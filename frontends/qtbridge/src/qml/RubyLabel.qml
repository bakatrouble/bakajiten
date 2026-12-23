// Heading furigana (Widgets RubyLabel parity): Qt has no native
// ruby, so ruby readings paint small above their kanji spans while
// kana runs sit plain — one clipped line at heading size. Spans
// are `{text, ruby}` objects from `DictionaryBackend.article_for`.
import QtQuick
import QtQuick.Controls
import Shadcn as Sh

Row {
    id: root
    property var spans: []
    property font baseFont: Qt.font({
        family: Sh.Theme.fontSans,
        pointSize: 20 * Sh.Theme.uiScale,
        bold: true
    })
    property font rubyFont: Qt.font({
        family: Sh.Theme.fontSans,
        pointSize: 10 * Sh.Theme.uiScale
    })
    clip: true

    FontMetrics {
        id: rubyMetrics
        font: root.rubyFont
    }
    FontMetrics {
        id: baseMetrics
        font: root.baseFont
    }

    // Base character under a label-local x (ArticleViewHover /
    // RubyLabel::characterAt parity): walk the span columns, then
    // measure inside multi-char (kana) runs. Surrogate pairs move
    // as one.
    function charAt(x) {
        let acc = 0
        for (let i = 0; i < spanRepeater.count; i++) {
            let item = spanRepeater.itemAt(i)
            if (item === null)
                continue
            let w = item.width
            if (x >= acc && x < acc + w)
                return charInSpan(spanRepeater.model[i], x - acc)
            acc += w
        }
        return ""
    }

    // Selection boundary index (0..base length) nearest a
    // label-local x (charAt's index counterpart for drag
    // selection): walk span columns, then nearest boundary.
    function indexAt(x) {
        let accX = 0
        let accI = 0
        for (let i = 0; i < spanRepeater.count; i++) {
            let item = spanRepeater.itemAt(i)
            if (item === null)
                continue
            let w = item.width
            let span = spanRepeater.model[i]
            let base = span ? (span.text || "") : ""
            if (x >= accX && x < accX + w)
                return accI + indexInSpan(span, x - accX, w)
            accX += w
            accI += Array.from(base).length
        }
        return accI
    }

    function indexInSpan(span, x, w) {
        let base = span ? (span.text || "") : ""
        let chars = Array.from(base)
        if (chars.length <= 1)
            return x < w / 2 ? 0 : chars.length
        let lo = 0
        let hi = chars.length
        while (lo < hi) {
            let mid = (lo + hi) >> 1
            let pre = chars.slice(0, mid + 1).join("")
            if (baseMetrics.advanceWidth(pre) <= x)
                lo = mid + 1
            else
                hi = mid
        }
        // lo = first char whose end is past x; snap to nearest edge.
        if (lo > 0 && lo < chars.length) {
            let before = baseMetrics.advanceWidth(chars.slice(0, lo).join(""))
            let after = baseMetrics.advanceWidth(chars.slice(0, lo + 1).join(""))
            if (x - before > after - x)
                return lo + 1
        }
        return Math.min(lo, chars.length)
    }

    // Label-local x of a base-text boundary index (selection
    // highlight geometry, left-aligned measure like charAt).
    function xForIndex(idx) {
        let accX = 0
        let accI = 0
        for (let i = 0; i < spanRepeater.count; i++) {
            let item = spanRepeater.itemAt(i)
            if (item === null)
                continue
            let span = spanRepeater.model[i]
            let base = span ? (span.text || "") : ""
            let chars = Array.from(base)
            if (idx <= accI)
                return accX
            if (idx < accI + chars.length)
                return accX + (chars.length === 1 ? 0 : baseMetrics.advanceWidth(chars.slice(0, idx - accI).join("")))
            accX += item.width
            accI += chars.length
        }
        return accX
    }

    function charInSpan(span, x) {
        let base = span ? (span.text || "") : ""
        if (base === "")
            return ""
        // Single base char (the kanji case): the whole column.
        let chars = Array.from(base)
        if (chars.length === 1)
            return base
        let lo = 0, hi = chars.length
        while (lo < hi) {
            let mid = (lo + hi) >> 1
            let pre = chars.slice(0, mid + 1).join("")
            if (baseMetrics.advanceWidth(pre) <= x)
                lo = mid + 1
            else
                hi = mid
        }
        return chars[Math.min(lo, chars.length - 1)]
    }

    Repeater {
        id: spanRepeater
        model: root.spans
        delegate: Column {
            id: col
            required property var modelData
            // Ruby-to-base gap (Widgets rubyGap parity).
            spacing: 2
            width: Math.max(rubyLabel.implicitWidth, baseLabel.implicitWidth)
            Label {
                id: rubyLabel
                text: modelData.ruby || ""
                font: root.rubyFont
                // Dimmed() parity: PlaceholderText gray, not the
                // blue-gray secondary ink.
                color: Sh.Theme.mutedForeground
                width: col.width
                height: rubyMetrics.height
                horizontalAlignment: Text.AlignHCenter
                verticalAlignment: Text.AlignVCenter
                elide: Text.ElideRight
            }
            Label {
                id: baseLabel
                text: modelData.text
                font: root.baseFont
                color: Sh.Theme.foreground
                width: col.width
                horizontalAlignment: Text.AlignHCenter
                elide: Text.ElideRight
            }
        }
    }
}
