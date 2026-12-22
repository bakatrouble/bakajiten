// Shared horizontal candidate strip (kanji dialog strips):
// square cells, click-to-accept. Used by the kanji dialog.
import QtQuick
import QtQuick.Controls

ListView {
    id: root
    orientation: ListView.Horizontal
    boundsBehavior: Flickable.StopAtBounds
    clip: true
    // 2px gaps so each bordered cell reads separately (Breeze
    // toolbar rhythm); indexAt still resolves (gaps hit no cell).
    spacing: 2

    property var theme
    property int cellSize: 44
    signal accepted(string text)
    // Press starts selection/drag: the hover card must not trail.
    signal pressed()
    // Content glides under a static cursor (wheel): drop the card.
    signal contentMoved()

    // Character under a global point (CandidateList parity):
    // item at the point, first character of its text.
    function kanjiAtGlobal(g) {
        var p = root.mapFromGlobal(g.x, g.y)
        if (p.x < 0 || p.y < 0 || p.x >= root.width || p.y >= root.height)
            return ""
        var idx = root.indexAt(p.x, p.y)
        if (idx < 0)
            return ""
        var t = cellTextAt(idx)
        return t ? Array.from(t)[0] : ""
    }

    function cellTextAt(idx) {
        var m = root.model
        if (m === null || m === undefined)
            return ""
        // Rust list models expose a typed accessor (QML ListModel
        // has get(); QAbstractItemModel subclasses do not).
        if (m.candidate_text !== undefined) {
            try {
                return m.candidate_text(idx)
            } catch (e) {
                return ""
            }
        }
        // JS arrays may read back wrapped (not Array.isArray) but
        // stay indexable.
        var e = null
        try {
            e = m[idx]
        } catch (err) {
            return ""
        }
        if (e === null || e === undefined)
            return ""
        return (e.text !== undefined) ? e.text : String(e)
    }

    onContentXChanged: contentMoved()

    delegate: MButton {
        required property var model
        required property int index
        theme: root.theme
        width: root.cellSize
        height: root.height
        property string cellText: {
            if (model !== undefined && model !== null && model.text !== undefined)
                return model.text
            if (typeof modelData !== "undefined" && modelData !== undefined)
                return modelData
            return ""
        }
        text: cellText
        labelFont: theme.candidateFont
        ToolTip.text: "score"
        ToolTip.visible: hovered
        onPressed: root.pressed()
        onClicked: root.accepted(cellText)
    }

}
