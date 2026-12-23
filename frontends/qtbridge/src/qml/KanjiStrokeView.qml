// Stroke-order diagram + player port (KanjiStrokeView parity):
// KanjiVG polylines fitted by bounds into a gridded square,
// completed strokes full, the next drawn fractionally by arc
// length (constant pen speed), numbered badges (blue-to-green
// ramp) only for completed strokes. Playback ticks on a frame
// timer with wall-clock fractions (catch-up clamped), like the
// Widgets player; the dialog's buttons call the slots below.
import QtQuick
import Shadcn as Sh

Canvas {
    id: root
    property int speed: 5
    property int shown: 0
    property int total: 0
    property real partial: 0
    property bool playing: false
    property var strokes: []
    property real bx0: 0
    property real by0: 0
    property real bspanx: 0
    property real bspany: 0
    property real bspan: 0
    property real lastTick: 0

    onStrokesChanged: {
        parseStrokes()
        stop()
    }
    onWidthChanged: requestPaint()
    onHeightChanged: requestPaint()

    Timer {
        id: playTimer
        interval: 16
        repeat: true
        onTriggered: root.advance()
    }

    function strokeMs() {
        return 1100 - 100 * speed
    }
    function parseStrokes() {
        if (strokes === null || strokes === undefined)
            strokes = []
        var any = false
        bx0 = 0
        by0 = 0
        var x1 = 0
        var y1 = 0
        for (var i = 0; i < strokes.length; i++) {
            for (var j = 0; j < strokes[i].points.length; j++) {
                var px = strokes[i].points[j].x
                var py = strokes[i].points[j].y
                if (!any) {
                    bx0 = x1 = px
                    by0 = y1 = py
                    any = true
                } else {
                    bx0 = Math.min(bx0, px)
                    by0 = Math.min(by0, py)
                    x1 = Math.max(x1, px)
                    y1 = Math.max(y1, py)
                }
            }
        }
        bspanx = any ? x1 - bx0 : 0
        bspany = any ? y1 - by0 : 0
        bspan = Math.max(bspanx, bspany)
        total = strokes.length
    }
    function play() {
        if (total === 0)
            return
        if (shown >= total) {
            shown = 0
            partial = 0
        }
        lastTick = Date.now()
        playing = true
        playTimer.start()
        requestPaint()
    }
    function pause() {
        playing = false
        playTimer.stop()
        requestPaint()
    }
    function restart() {
        shown = 0
        partial = 0
        play()
    }
    function stop() {
        playing = false
        playTimer.stop()
        shown = total
        partial = 0
        requestPaint()
    }
    function stepForward() {
        playing = false
        playTimer.stop()
        shown = Math.min(shown + 1, total)
        partial = 0
        requestPaint()
    }
    function stepBack() {
        playing = false
        playTimer.stop()
        shown = Math.max(shown - 1, 0)
        partial = 0
        requestPaint()
    }
    function advance() {
        if (total === 0 || shown >= total) {
            playing = false
            playTimer.stop()
            return
        }
        var now = Date.now()
        var elapsed = now - lastTick
        lastTick = now
        if (elapsed < 0)
            elapsed = 16
        // Catch-up clamp (4 frames): stalled ticks resume
        // smoothly instead of jumping whole strokes.
        partial += Math.min(elapsed, 64) / strokeMs()
        if (partial >= 1) {
            partial = 0
            shown++
            if (shown >= total) {
                playing = false
                playTimer.stop()
            }
        }
        requestPaint()
    }

    // HSL to #rrggbb (Canvas fillStyle has no hsl() parsing).
    function hslHex(h, s, l) {
        var c = (1 - Math.abs(2 * l - 1)) * s
        var x = c * (1 - Math.abs((h / 60) % 2 - 1))
        var m = l - c / 2
        var r = 0, g = 0, b = 0
        if (h < 60) { r = c; g = x }
        else if (h < 120) { r = x; g = c }
        else if (h < 180) { g = c; b = x }
        else if (h < 240) { g = x; b = c }
        else if (h < 300) { r = x; b = c }
        else { r = c; b = x }
        function comp(v) {
            var n = Math.round((v + m) * 255).toString(16)
            return n.length === 1 ? "0" + n : n
        }
        return "#" + comp(r) + comp(g) + comp(b)
    }

    // Sub-polyline covering `fraction` of a stroke by arc length
    // (recognizer stroke_slice parity).
    function arcSlice(pts, fraction) {
        if (!pts || pts.length === 0 || fraction <= 0)
            return []
        var first = pts[0]
        if (pts.length === 1)
            return [first]
        var segs = []
        var totalLen = 0
        for (var i = 0; i + 1 < pts.length; i++) {
            var len = Math.hypot(pts[i + 1].x - pts[i].x, pts[i + 1].y - pts[i].y)
            segs.push(len)
            totalLen += len
        }
        if (totalLen <= 0)
            return [first]
        var target = Math.min(fraction, 1) * totalLen
        var out = [first]
        for (var k = 0; k < segs.length; k++) {
            var seg = segs[k]
            if (target > seg) {
                target -= seg
                out.push(pts[k + 1])
            } else {
                var t = seg > 0 ? target / seg : 0
                out.push({x: pts[k].x + t * (pts[k + 1].x - pts[k].x), y: pts[k].y + t * (pts[k + 1].y - pts[k].y)})
                break
            }
        }
        return out
    }

    onPaint: {
        var ctx = getContext("2d")
        ctx.clearRect(0, 0, width, height)
        ctx.fillStyle = Sh.Theme.muted
        ctx.fillRect(0, 0, width, height)
        if (strokes.length === 0)
            return
        var minDim = Math.min(width, height)
        var badge = Math.max(12, minDim * 0.075)
        var margin = badge * 1.1
        var cell = Math.max(1, minDim - 2 * margin)
        var scale = bspan > 0 ? cell / bspan : 1
        var ox = (width - cell) / 2
        var oy = (height - cell) / 2
        // Center the narrower ink dimension in the fitted
        // square (the grid square itself stays on ox/oy/cell).
        function mx(px) { return ox + (cell - bspanx * scale) / 2 + (px - bx0) * scale }
        function my(py) { return oy + (cell - bspany * scale) / 2 + (py - by0) * scale }
        // Grid over the fitted square.
        ctx.strokeStyle = Sh.Theme.border
        ctx.lineWidth = 1
        ctx.strokeRect(ox, oy, cell, cell)
        ctx.beginPath()
        for (var gi = 1; gi < 4; gi++) {
            var t = ox + cell * gi / 4
            var u = oy + cell * gi / 4
            ctx.moveTo(t, oy)
            ctx.lineTo(t, oy + cell)
            ctx.moveTo(ox, u)
            ctx.lineTo(ox + cell, u)
        }
        ctx.stroke()
        // Strokes: completed full, next fractional.
        var ink = Sh.Theme.foreground
        var lineW = Math.max(3, minDim * 0.035)
        ctx.strokeStyle = ink
        ctx.lineWidth = lineW
        ctx.lineCap = "round"
        ctx.lineJoin = "round"
        var done = Math.max(0, Math.min(shown, strokes.length))
        function polyline(pts) {
            ctx.beginPath()
            for (var i = 0; i < pts.length; i++) {
                if (i === 0)
                    ctx.moveTo(mx(pts[i].x), my(pts[i].y))
                else
                    ctx.lineTo(mx(pts[i].x), my(pts[i].y))
            }
            ctx.stroke()
        }
        for (var s = 0; s < done; s++)
            polyline(strokes[s].points)
        if (partial > 0 && done < strokes.length) {
            var sub = arcSlice(strokes[done].points, partial)
            if (sub.length === 1) {
                ctx.fillStyle = ink
                ctx.beginPath()
                ctx.arc(mx(sub[0].x), my(sub[0].y), lineW / 2, 0, 2 * Math.PI)
                ctx.fill()
                ctx.strokeStyle = ink
            } else if (sub.length > 1) {
                polyline(sub)
            }
        }
        // Numbered badges for completed strokes (overlap-free
        // placement; pointer triangle into the stroke start).
        var gap = badge * 0.1
        var placed = []
        function defaultDir(dx, dy) {
            if (Math.abs(dx) + Math.abs(dy) < 1 || Math.abs(dx) >= Math.abs(dy))
                return [0.7071, -0.7071]
            return [-1, 0]
        }
        function badgeRectFor(i) {
            if (strokes[i].points.length === 0)
                return null
            var sx = mx(strokes[i].points[0].x)
            var sy = my(strokes[i].points[0].y)
            var ex = mx(strokes[i].points[strokes[i].points.length - 1].x)
            var ey = my(strokes[i].points[strokes[i].points.length - 1].y)
            var candidates = function (dist) {
                var out = []
                var dd = defaultDir(ex - sx, ey - sy)
                out.push([dd[0] * dist, dd[1] * dist])
                var compass = [[1, 0], [0.7071, 0.7071], [0, 1], [-0.7071, 0.7071], [-1, 0], [-0.7071, -0.7071], [0, -1], [0.7071, -0.7071]]
                for (var c = 0; c < compass.length; c++)
                    out.push([compass[c][0] * dist, compass[c][1] * dist])
                return out
            }
            var dists = [1.0, 1.9]
            for (var di = 0; di < dists.length; di++) {
                var cands = candidates(dists[di])
                for (var ci = 0; ci < cands.length; ci++) {
                    var cx = Math.max(badge / 2, Math.min(width - badge / 2, sx + cands[ci][0] * badge))
                    var cyy = Math.max(badge / 2, Math.min(height - badge / 2, sy + cands[ci][1] * badge))
                    var rect = {x: cx - badge / 2, y: cyy - badge / 2}
                    var clash = false
                    for (var pi = 0; pi < placed.length; pi++) {
                        var pr = placed[pi]
                        if (pr !== null && rect.x < pr.x + badge + gap && rect.x + badge + gap > pr.x && rect.y < pr.y + badge + gap && rect.y + badge + gap > pr.y) {
                            clash = true
                            break
                        }
                    }
                    if (!clash)
                        return rect
                }
            }
            var dd2 = defaultDir(ex - sx, ey - sy)
            var fx = Math.max(badge / 2, Math.min(width - badge / 2, sx + dd2[0] * badge))
            var fy = Math.max(badge / 2, Math.min(height - badge / 2, sy + dd2[1] * badge))
            return {x: fx - badge / 2, y: fy - badge / 2}
        }
        for (var b = 0; b < done; b++) {
            var rect = badgeRectFor(b)
            placed.push(rect)
            if (rect === null)
                continue
            var hue = (0.62 + (strokes.length > 1 ? (0.33 - 0.62) * b / (strokes.length - 1) : 0)) * 360
            var fill = hslHex(hue, 0.70, 0.42)
            var ccx = rect.x + badge / 2
            var ccy = rect.y + badge / 2
            var stx = mx(strokes[b].points[0].x)
            var sty = my(strokes[b].points[0].y)
            ctx.fillStyle = fill
            var rr = badge / 3
            ctx.beginPath()
            ctx.moveTo(rect.x + rr, rect.y)
            ctx.arcTo(rect.x + badge, rect.y, rect.x + badge, rect.y + badge, rr)
            ctx.arcTo(rect.x + badge, rect.y + badge, rect.x, rect.y + badge, rr)
            ctx.arcTo(rect.x, rect.y + badge, rect.x, rect.y, rr)
            ctx.arcTo(rect.x, rect.y, rect.x + badge, rect.y, rr)
            ctx.closePath()
            ctx.fill()
            var dx = ccx - stx
            var dy = ccy - sty
            var dist = Math.max(1, Math.hypot(dx, dy))
            var alongX = dx / dist
            var alongY = dy / dist
            var baseX = stx + alongX * badge * 0.55
            var baseY = sty + alongY * badge * 0.55
            var half = badge * 0.24
            ctx.beginPath()
            ctx.moveTo(stx, sty)
            ctx.lineTo(baseX - alongY * half, baseY + alongX * half)
            ctx.lineTo(baseX + alongY * half, baseY - alongX * half)
            ctx.closePath()
            ctx.fill()
            var fam = Sh.Theme.fontSans
            ctx.font = "bold " + Math.max(7, badge * 0.55) + "px '" + (fam !== "" ? fam : "sans-serif") + "'"
            ctx.fillStyle = "#FFFFFF"
            ctx.textAlign = "center"
            ctx.textBaseline = "middle"
            ctx.fillText(String(b + 1), ccx, ccy + 1)
        }
    }
}
