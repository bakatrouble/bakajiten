// Stroke-capture canvas port (CanvasWidget): raw canvas pixels
// in, finished + open strokes paint, uniform auto-fit grid,
// grid toggle. Resize never rescales drawn ink: pixels convert
// to pen space on submit only. Emits finished strokes after each
// pen release; accepts whole text to insert.
import QtQuick
import Shadcn as Sh

Canvas {
    id: root
    property bool gridEnabled: true
    property var strokes: []       // finished strokes: [[[x,y]...]]
    property var current: []       // open stroke points
    signal strokeFinished(var strokes)
    // Right-click clears (parity with the toolbar Clear button):
    // handled one level up, which also resets the backend.
    signal cleared()

    function setStrokes(s) {
        strokes = s
        requestPaint()
    }
    function clear() {
        strokes = []
        current = []
        requestPaint()
    }
    onPaint: {
        let ctx = getContext("2d")
        // Paper + grid + ink (Audacity tertiary surface roles).
        ctx.fillStyle = Sh.Theme.muted.toString()
        ctx.fillRect(0, 0, width, height)
        if (gridEnabled) {
            // Uniform lattice, refit every paint: as many 40px
            // cells as fit (at least one each way), grown uniformly
            // to fill, block centered. Mirrors CanvasWidget.
            let m = 40
            let cols = Math.max(1, Math.floor(width / m))
            let rows = Math.max(1, Math.floor(height / m))
            let cell = Math.max(1, Math.floor(Math.min(width / cols, height / rows)))
            let ox = (width - cols * cell) / 2, oy = (height - rows * cell) / 2
            ctx.strokeStyle = Sh.Theme.border.toString()
            ctx.lineWidth = 1
            ctx.beginPath()
            for (let i = 0; i <= cols; i++) {
                ctx.moveTo(ox + i * cell, oy)
                ctx.lineTo(ox + i * cell, oy + rows * cell)
            }
            for (let j = 0; j <= rows; j++) {
                ctx.moveTo(ox, oy + j * cell)
                ctx.lineTo(ox + cols * cell, oy + j * cell)
            }
            ctx.stroke()
        }
        ctx.strokeStyle = Sh.Theme.foreground.toString()
        ctx.lineWidth = 3
        ctx.lineCap = "round"
        function paintStroke(pts) {
            if (pts.length === 0)
                return
            ctx.beginPath()
            let p0 = pts[0]
            ctx.moveTo(p0[0], p0[1])
            for (let i = 1; i < pts.length; i++) {
                let p = pts[i]
                ctx.lineTo(p[0], p[1])
            }
            ctx.stroke()
        }
        for (let i = 0; i < strokes.length; i++)
            paintStroke(strokes[i])
        // Open stroke reads amber (activeStroke parity).
        ctx.strokeStyle = Sh.Theme.primary.toString()
        paintStroke(current)
    }

    MouseArea {
        anchors.fill: parent
        acceptedButtons: Qt.LeftButton | Qt.RightButton
        // Right-drag never draws: only the press button paints.
        property int pressButton: Qt.LeftButton
        onPressed: mouse => {
            pressButton = mouse.button
            if (mouse.button === Qt.RightButton) {
                root.clear()
                root.cleared()
                return
            }
            root.current = [[mouse.x, mouse.y]]
            root.requestPaint()
        }
        onPositionChanged: mouse => {
            if (pressed && pressButton === Qt.LeftButton) {
                root.current = root.current.concat([[mouse.x, mouse.y]])
                root.requestPaint()
            }
        }
        onReleased: {
            if (pressButton !== Qt.LeftButton)
                return
            if (root.current.length > 0) {
                root.strokes.push(root.current)
                root.current = []
                root.requestPaint()
                root.strokeFinished(root.strokes)
            }
        }
    }
}
