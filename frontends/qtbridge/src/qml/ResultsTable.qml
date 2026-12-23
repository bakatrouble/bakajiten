// Shared results table (DictionaryTable parity): a proper
// TableView with header view, gridlines, hover wash, selection and
// lazy row shaping. Used by the main dictionary view and the kanji
// dialog Words tab alike.
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Shadcn as Sh

Item {
    id: root

    property var model
    property var shaper
    property bool wordMode: false
    property string queryText: ""
    property bool prefixOn: true
    property bool suffixOn: false
    property int scopeIndex: 0
    // Parents (DictionaryView/KanjiDialog) still bind this; colors
    // now come from Sh.Theme, so it is kept only as a harmless prop.
    property bool dark: true
    property int currentRow: -1
    // Single focused selection across cells: only the cell being
    // dragged keeps a highlight; any previous one is cleared.
    property var selectedCell: null
    // Row-level hover (DictionaryTable hover-row parity): each
    // cell reports, the whole row washes as one — no per-cell
    // seams or flicker when crossing columns.
    property int hoverRow: -1
    property var colWidths: [140, 140]
    // Meaning column width (Widgets parity: fixed 6000 px, far
    // beyond the viewport) so long glosses scroll horizontally
    // in the table instead of clipping at the viewport edge.
    property int meaningWidth: 6000

    signal rowSelected(int row)
    signal openKanji(string ch)
    signal openWord(string text)
    signal widthsChanged(real w0, real w1)
    // KanjiHover surface contract: press starts selection/drag,
    // content glides under a static cursor (wheel/scroll).
    signal pressed
    signal contentMoved

    function saveWidths() {
        // root.colWidths is the source of truth: table.columnWidth
        // reads back a stale/minimum value while the model is
        // empty (setColumnWidth is ignored at 0 rows).
        widthsChanged(root.colWidths[0], root.colWidths[1])
    }

    function rowH() {
        return Math.max(24, Math.round(30 * Sh.Theme.uiScale))
    }

    // Tag tooltips for the meaning column (RunLabel parity):
    // attached ToolTips only fire on interactive Controls, so the
    // tip is a managed popup in overlay coordinates with the
    // single global show delay (200 ms), like the article runs.
    // The shaper's tagSpans carry (start, end, tip) in rendered
    // plain-text offsets, resolved through TextEdit.positionAt.
    ToolTip {
        id: tagTip
        parent: Overlay.overlay
        visible: false
    }
    Timer {
        id: tagTipTimer
        interval: 200
        onTriggered: tagTip.visible = true
    }
    function hideTagTip() {
        tagTipTimer.stop()
        tagTip.visible = false
    }
    function hoverTagTip(cellText, spans, mouse, mx, my) {
        // Outside the text block: nothing to tip.
        if (mx < cellText.x || mx > cellText.x + cellText.width || my < cellText.y || my > cellText.y + cellText.height) {
            hideTagTip()
            return
        }
        let pos = cellText.positionAt(mx - cellText.x, my - cellText.y)
        if (pos < 0) {
            hideTagTip()
            return
        }
        let tip = ""
        for (let i = 0; i < spans.length; i++) {
            if (pos >= spans[i].s && pos < spans[i].e) {
                tip = spans[i].tip
                break
            }
        }
        if (tip === "") {
            hideTagTip()
            return
        }
        let p = mouse.mapToItem(Overlay.overlay, mx, my)
        tagTip.x = p.x + 12
        tagTip.y = p.y + 18
        tagTip.text = tip
        tagTip.visible = false
        tagTipTimer.restart()
    }

    FontMetrics {
        id: cellMetrics
        // Same face as the cells: hover character resolution
        // measures what the delegate paints.
        font: Qt.font({
            family: Sh.Theme.fontSans,
            pointSize: 10 * Sh.Theme.uiScale
        })
    }

    // Binary search on shaped advances (DictionaryTable cell
    // parity): surrogate pairs move as one.
    function charAtX(text, x) {
        if (!text || x < 0)
            return ""
        let chars = Array.from(text)
        let lo = 0, hi = chars.length
        while (lo < hi) {
            let mid = (lo + hi) >> 1
            let pre = chars.slice(0, mid + 1).join("")
            if (cellMetrics.advanceWidth(pre) <= x)
                lo = mid + 1
            else
                hi = mid
        }
        // Past the last character's advance: no character (hover
        // and double-click must not resolve to the final glyph).
        if (lo >= chars.length)
            return ""
        return chars[lo] || ""
    }

    // Character under a global point (DictionaryTable::kanjiAt
    // parity): row/column from content geometry, then the measured
    // char. Headers and misses resolve empty.
    //
    // `table` starts below the header view, so its origin is the
    // first content row: the row is the content offset
    // (`p + contentY`) over the uniform row height, and the column
    // is the content x (`p + contentX`) over the live column
    // widths. The delegate text sits 4 px inside the cell edge.
    function kanjiAtGlobal(g) {
        let p = table.mapFromGlobal(g.x, g.y)
        if (p.x < 0 || p.y < 0 || p.x >= table.width || p.y >= table.height)
            return ""
        let rh = root.rowH()
        let row = Math.floor((p.y + table.contentY) / rh)
        if (row < 0 || row >= table.rows)
            return ""
        let cx = p.x + table.contentX
        let w0 = root.colWidths[0], w1 = root.colWidths[1]
        let col = -1, cellX = 0
        if (cx < w0) {
            col = 0
            cellX = cx
        } else if (cx < w0 + w1) {
            col = 1
            cellX = cx - w0
        } else {
            col = 2
            cellX = cx - w0 - w1
        }
        let text = ""
        try {
            text = root.model.hover_text(row, col)
        } catch (e) {
            return ""
        }
        return charAtX(text, cellX - 4)
    }

    function layoutColumns() {
        // Widths come from columnWidthProvider (below); force a
        // re-measure so drags and resizes apply immediately.
        // Deferred: grips fire mid-layout (colWidths binding),
        // where forceLayout warns and no-ops anyway.
        Qt.callLater(function () {
            table.forceLayout()
        })
    }

    // WM resize drags fire onWidthChanged per pixel; debouncing the
    // relayout keeps it off the drag path (a callLater per tick
    // queues redundant forceLayouts that render behind the cursor).
    Timer {
        id: resizeLayoutTimer
        interval: 80
        onTriggered: table.forceLayout()
    }

    // Table surface: dialog popover tone.
    Rectangle {
        anchors.fill: parent
        radius: Sh.Theme.radiusLg
        color: Sh.Theme.popover
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: 0

        HorizontalHeaderView {
            id: header
            syncView: table
            movableColumns: false
            // Not mouse-flickable (syncView still drives it).
            interactive: false
            // "display" is not a model role (roles are idx,
            // deinflected, inflection, matched); point the view at a
            // real one to silence the role warning.
            textRole: "idx"
            Layout.fillWidth: true
            clip: true
            delegate: Item {
                required property int column
                implicitHeight: headerLabel.implicitHeight + 10
                Rectangle {
                    anchors.fill: parent
                    topLeftRadius: column === 0 ? Sh.Theme.radiusLg : 0
                    topRightRadius: column === 2 ? Sh.Theme.radiusLg : 0
                    color: Sh.Theme.secondary
                }
                Label {
                    id: headerLabel
                    anchors.fill: parent
                    anchors.leftMargin: Sh.Theme.space2
                    verticalAlignment: Text.AlignVCenter
                    text: ["Heading", "Reading", "Meaning"][column]
                    font: Qt.font({
                        family: Sh.Theme.fontSans,
                        pointSize: 10 * Sh.Theme.uiScale,
                        bold: true
                    })
                    color: Sh.Theme.foreground
                    elide: Text.ElideRight
                    background: Rectangle {
                        color: Sh.Theme.secondary
                    }
                }
                // Bottom border at delegate level (full column width):
                // riding on the Label background insets it by the
                // label padding, leaving gaps at the column edges.
                Rectangle {
                    anchors.bottom: parent.bottom
                    width: parent.width
                    height: 1
                    color: Sh.Theme.border
                }
                // Vertical column separators (Breeze header parity):
                // one between each pair of columns, matching the
                // cell gridlines below.
                Rectangle {
                    anchors.right: parent.right
                    width: 1
                    height: parent.height
                    color: Sh.Theme.border
                    visible: column < 2
                }
                // Column resize grip (the default delegate's handle is
                // replaced along with the default delegate).
                MouseArea {
                    width: 8
                    anchors.right: parent.right
                    anchors.top: parent.top
                    anchors.bottom: parent.bottom
                    cursorShape: Qt.SplitHCursor
                    enabled: false
                    property int startX: 0
                    property int startW: 0
                    onPressed: mouse => {
                        startX = mouse.x
                        startW = table.columnWidth(column)
                    }
                    onPositionChanged: mouse => {
                        if (pressed)
                            table.setColumnWidth(column, Math.max(40, startW + (mouse.x - startX)))
                    }
                    onReleased: root.saveWidths()
                    onDoubleClicked: table.setColumnWidth(column, 250)
                }
            }
        }

        TableView {
            id: table
            objectName: "resultsTableView"
            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true
            focus: true
            boundsBehavior: Flickable.StopAtBounds
            // Dragging never scrolls (cell MouseArea preventStealing:
            // press-and-hold drag selects cell text, copy parity);
            // wheel and scrollbars pan. interactive must stay true
            // or the Flickable swallows wheel scrolling entirely.
            interactive: true
            model: root.model
            selectionBehavior: TableView.SelectRows
            Component.onCompleted: root.layoutColumns()
            onWidthChanged: resizeLayoutTimer.restart()
            // Uniform single-line rows like DictionaryTable.
            rowHeightProvider: function (row) {
                return root.rowH()
            }
            // Column widths from root state (provider re-queries on
            // forceLayout; setColumnWidth alone is ignored at 0 rows).
            columnWidthProvider: function (column) {
                if (column === 0)
                    return root.colWidths[0]
                if (column === 1)
                    return root.colWidths[1]
                return root.meaningWidth
            }
            onContentXChanged: {
                root.hideTagTip()
                root.contentMoved()
            }
            onContentYChanged: {
                root.hideTagTip()
                root.contentMoved()
            }
            // New search results under a stationary cursor: the hover
            // card belongs to the old rows, dismiss it like a scroll.
            onRowsChanged: {
                root.layoutColumns()
                root.contentMoved()
            }
            // Both scrollbars stay live (vertical wheel/drag on the
            // bar, horizontal for wide resized columns).
            ScrollBar.vertical: ScrollBar {}
            ScrollBar.horizontal: ScrollBar {}

            delegate: ResultsCell {
                host: root
            }

            Keys.onUpPressed: {
                if (root.currentRow > 0) {
                    root.currentRow--
                    root.rowSelected(root.currentRow)
                }
            }
            Keys.onDownPressed: {
                if (table.rows > 0 && root.currentRow + 1 < table.rows) {
                    root.currentRow++
                    root.rowSelected(root.currentRow)
                }
            }
        }
    } // inner column: header + table

    // Column resize grips overlaid above the header (plain Item
    // children, so layout never overrides their geometry).
    // Global-coordinate drag deltas: grip-local mouse.x feeds
    // back through the moving grip x (halved/unstable widths).
    MouseArea {
        id: colGrip0
        width: 9
        height: header.height
        x: root.colWidths[0] - 4
        y: 0
        z: 10
        cursorShape: Qt.SplitHCursor
        property real startGX: 0
        property int startW: 0
        onPressed: mouse => {
            startGX = mapToGlobal(mouse.x, mouse.y).x
            startW = root.colWidths[0]
        }
        onPositionChanged: mouse => {
            if (!pressed)
                return
            let w = Math.max(40, startW + (mapToGlobal(mouse.x, mouse.y).x - startGX))
            root.colWidths = [w, root.colWidths[1]]
            root.layoutColumns()
        }
        onReleased: root.saveWidths()
    }
    MouseArea {
        id: colGrip1
        width: 9
        height: header.height
        x: root.colWidths[0] + root.colWidths[1] - 4
        y: 0
        z: 10
        cursorShape: Qt.SplitHCursor
        property real startGX: 0
        property int startW: 0
        onPressed: mouse => {
            startGX = mapToGlobal(mouse.x, mouse.y).x
            startW = root.colWidths[1]
        }
        onPositionChanged: mouse => {
            if (!pressed)
                return
            let w = Math.max(40, startW + (mapToGlobal(mouse.x, mouse.y).x - startGX))
            root.colWidths = [root.colWidths[0], w]
            root.layoutColumns()
        }
        onReleased: root.saveWidths()
    }
}
