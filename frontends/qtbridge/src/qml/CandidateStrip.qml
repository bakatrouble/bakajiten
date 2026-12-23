// Shared horizontal candidate strip (kanji dialog strips):
// square cells, click-to-accept. Used by the kanji dialog.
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

    property int cellSize: 44
    signal accepted(string text)
    // Press starts selection/drag: the hover card must not trail.
    signal pressed
    // Content glides under a static cursor (wheel): drop the card.
    signal contentMoved

    // Character under a global point (CandidateList parity):
    // item at the point, first character of its text.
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

    // Vertical wheel scrolls horizontally (strip convention).
    WheelHandler {
        acceptedDevices: PointerDevice.Mouse
        onWheel: wheel => {
            if (root.scrollByWheel(wheel.angleDelta.y, wheel.angleDelta.x))
                wheel.accepted = true
        }
    }

    onContentXChanged: contentMoved()

    // Vertical wheel scrolls horizontally (strip convention).
    function scrollByWheel(dy, dx) {
        let d = dy !== 0 ? dy : dx
        if (d === 0)
            return false
        let maxX = Math.max(0, contentWidth - width)
        contentX = Math.max(0, Math.min(maxX, contentX - d * 0.5))
        return true
    }

    delegate: Item {
        required property var model
        required property var modelData
        required property int index
        width: root.cellSize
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
            color: chipMouse.pressed ? Sh.Theme.primary : chipMouse.containsMouse ? Sh.Theme.alpha(Sh.Theme.foreground, 0.16) : Sh.Theme.secondary
        }
        Label {
            anchors.centerIn: parent
            text: cellText
            font: Qt.font({
                family: Sh.Theme.fontSans,
                pixelSize: 24 * Sh.Theme.uiScale
            })
            color: chipMouse.pressed ? "white" : Sh.Theme.foreground
        }
        MouseArea {
            id: chipMouse
            anchors.fill: parent
            hoverEnabled: true
            onWheel: wheel => {
                if (root.scrollByWheel(wheel.angleDelta.y, wheel.angleDelta.x))
                    wheel.accepted = true
            }
            onPressed: root.pressed()
            onClicked: root.accepted(cellText)
        }
    }
}
