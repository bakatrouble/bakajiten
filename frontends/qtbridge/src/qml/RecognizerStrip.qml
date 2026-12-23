// Recognizer-only horizontal candidate strip (CandidateStrip
// parity, exclusive to the handwriting panel): half-height rows,
// content-width cells (never square-forced), no tint,
// click-to-accept. Used only by RecognizerPanel.
import QtQuick
import QtQuick.Controls
import Shadcn as Sh

ListView {
    id: root
    orientation: ListView.Horizontal
    boundsBehavior: Flickable.StopAtBounds
    clip: true
    // 2px gaps so each bordered cell reads separately (Breeze
    // toolbar rhythm); indexAt still resolves (gaps hit no cell).
    spacing: 2

    signal accepted(string text)
    // Press starts selection/drag: the hover card must not trail.
    signal pressed()
    // Content glides under a static cursor (wheel): drop the card.
    signal contentMoved()

    // Character under a global point: item at the point, first
    // character of its text.
    function kanjiAtGlobal(g) {
        let p = root.mapFromGlobal(g.x, g.y)
        if (p.x < 0 || p.y < 0 || p.x >= root.width || p.y >= root.height)
            return ""
        let idx = root.indexAt(p.x, p.y)
        if (idx < 0)
            return ""
        let t = cellTextAt(idx)
        return t ? Array.from(t)[0] : ""
    }

    function cellTextAt(idx) {
        let m = root.model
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
        let e = null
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

    // Plain-Item chips (not a button): buttons swallow wheel
    // events, which kept the strip from wheel-scrolling. The
    // MouseArea below owns press/hover; clicks never take focus
    // (focus-out would drop the field selection the pick must
    // replace, like the Widgets strip).
    delegate: Item {
        required property var model
        required property int index
        // Content width (never square-forced); height follows the
        // strip row. The 22px floor keeps single glyphs tappable.
        width: Math.max(22, chipLabel.implicitWidth + 24)
        height: root.height
        property string cellText: {
            if (model !== undefined && model !== null && model.text !== undefined)
                return model.text
            if (typeof modelData !== "undefined" && modelData !== undefined)
                return modelData
            return ""
        }
        Rectangle {
            anchors.fill: parent
            radius: Sh.Theme.radius
            border.width: 1
            border.color: Sh.Theme.border
            color: chipMouse.pressed ? Sh.Theme.primary
                : chipMouse.containsMouse ? Sh.Theme.accent
                : Sh.Theme.secondary
        }
        Label {
            id: chipLabel
            anchors.centerIn: parent
            text: cellText
            font: Qt.font({ family: Sh.Theme.fontSans, pixelSize: 20 * Sh.Theme.uiScale })
            color: chipMouse.pressed ? "white" : Sh.Theme.foreground
        }
        MouseArea {
            id: chipMouse
            anchors.fill: parent
            hoverEnabled: true
            ToolTip.text: "score"
            ToolTip.visible: containsMouse
            onPressed: root.pressed()
            onClicked: root.accepted(cellText)
        }
    }

    // Vertical wheel scrolls the horizontal strip (Flickable only
    // takes horizontal deltas natively).
    WheelHandler {
        onWheel: event => {
            let d = event.angleDelta.y !== 0 ? event.angleDelta.y : event.angleDelta.x
            root.contentX = Math.max(0, Math.min(root.contentWidth - root.width,
                                                  root.contentX - d * 0.5))
            event.accepted = true
        }
    }

}
