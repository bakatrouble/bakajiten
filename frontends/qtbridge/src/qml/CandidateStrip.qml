// Shared horizontal candidate strip: click-to-accept cells.
// Fixed square cells (cellSize) by default (kanji dialog
// strips); content-width cells when fixedCellSize is false
// (recognizer panel candidates).
import QtQuick
import QtQuick.Controls
import Shadcn as Sh

ListView {
    id: root
    orientation: ListView.Horizontal
    boundsBehavior: Flickable.StopAtBounds
    clip: true
    // No gaps: cells butt against each other (CandidateList parity).
    spacing: 0
    flickDeceleration: 8000

    property int cellSize: 44
    property bool fixedCellSize: true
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
            if (root.scrollByWheel(wheel.angleDelta.y))
                wheel.accepted = true
        }
    }

    onContentXChanged: contentMoved()

    // Vertical wheel scrolls horizontally via Flickable.flick
    // at absolute velocity (dy * 12, flickDeceleration 8000):
    // each event flings a bounded distance, snappy accel/decel.
    // bounded distance like the table's native wheel scroll,
    // no accumulated momentum. Hi-res small deltas give small
    // velocities that still move while events stream.
    function scrollByWheel(dy) {
        if (dy === 0)
            return false
        flick(dy * 12, 0)
        return true
    }

    // Wheel overlay above the chips but button-transparent:
    // chip MouseAreas and Flickable's own wheel handling both
    // swallow wheel events before the root handler can see
    // them (over chips and in the gaps between them alike).
    MouseArea {
        anchors.fill: parent
        acceptedButtons: Qt.NoButton
        onWheel: wheel => {
            if (root.scrollByWheel(wheel.angleDelta.y))
                wheel.accepted = true
        }
    }

    delegate: Item {
        required property var model
        required property var modelData
        required property int index
        width: root.fixedCellSize ? root.cellSize : Math.max(22, chipLabel.implicitWidth + 24)
        height: root.height
        property string cellText: {
            if (model !== undefined && model !== null && model.text !== undefined)
                return model.text
            if (typeof modelData !== "undefined" && modelData !== undefined)
                return modelData
            return ""
        }
        // CandidateListDelegate parity: square, borderless;
        // hover inverts in dark, washes in light.
        Rectangle {
            anchors.fill: parent
            color: {
                if (!chipMouse.containsMouse && !chipMouse.pressed)
                    return "transparent"
                if (Sh.Theme.dark)
                    return Sh.Theme.foreground
                return Sh.Theme.muted
            }
        }
        Label {
            id: chipLabel
            anchors.centerIn: parent
            text: cellText
            font: Qt.font({
                family: Sh.Theme.fontSans,
                pixelSize: (root.fixedCellSize ? 24 : 20) * Sh.Theme.uiScale
            })
            color: (chipMouse.containsMouse || chipMouse.pressed) && Sh.Theme.dark ? Sh.Theme.background : Sh.Theme.foreground
        }
        MouseArea {
            id: chipMouse
            anchors.fill: parent
            hoverEnabled: true
            onPressed: root.pressed()
            onClicked: root.accepted(cellText)
        }
    }
}
