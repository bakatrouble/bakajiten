// Results table cell (the ResultsTable TableView delegate):
// shaped heading/reading/meaning text with gridlines, hover
// wash, drag text selection in the heading/reading columns,
// meaning-tag tooltips, and double-click kanji/word opening.
// `host` is the ResultsTable root (model, selection state,
// tag-tip helpers, kanjiAtGlobal, openKanji/openWord).
import QtQuick
import Shadcn as Sh

Item {
    id: cell
    required property int row
    required property int column
    required property var model
    property var host
    property var shaped: host.shaper.shape_for(model.idx, host.queryText, host.scopeIndex, model.inflection || "", model.matched || "", host.prefixOn, host.suffixOn, Sh.Theme.dark, row === host.currentRow, Sh.Theme.primaryForeground.toString())

    // Gridlines (QTableView parity).
    Rectangle {
        anchors.right: parent.right
        width: 1
        height: parent.height
        color: Sh.Theme.border
        opacity: 0.6
        visible: column < 2
    }
    Rectangle {
        anchors.bottom: parent.bottom
        width: parent.width
        height: 1
        color: Sh.Theme.border
        opacity: 0.6
    }
    Rectangle {
        anchors.fill: parent
        color: {
            if (row === host.currentRow)
                return Sh.Theme.primary
            if (row === host.hoverRow)
                return Sh.Theme.alpha(Sh.Theme.foreground, 0.16)
            if (model.deinflected)
                return Sh.Theme.dark ? "#26926BFF" : "#1AA09EEF"
            return "transparent"
        }
    }
    // Hover wash only — the card belongs to the
    // window-level KanjiHover controller now.
    HoverHandler {
        onHoveredChanged: {
            if (hovered) {
                host.hoverRow = row
            } else if (host.hoverRow === row) {
                host.hoverRow = -1
            }
        }
    }
    // Full-row-height selection fill (the TextEdit's own
    // selection paints only the glyph line band): rect
    // behind the text spanning the selected chars.
    Rectangle {
        visible: cellText.selectionStart < cellText.selectionEnd
        // positionToRectangle gives caret-boundary x per
        // index (width is the caret): span start..end.
        x: cellText.x + cellText.positionToRectangle(cellText.selectionStart).x
        width: cellText.positionToRectangle(cellText.selectionEnd).x - cellText.positionToRectangle(cellText.selectionStart).x
        y: 0
        height: parent.height
        color: row === host.currentRow ? "white" : Sh.Theme.primary
    }
    // Column resize grip (the default delegate's handle is
    // replaced along with the default delegate).
    TextEdit {
        id: cellText
        // Selectable heading/reading (copy parity): the
        // TextEdit only renders — the MouseArea above owns
        // press/drag/dblclick and drives selection through
        // select()/deselect() (native grab would swallow the
        // row/dblclick gestures).
        // Width from root state, not table.columnWidth():
        // view-method calls collapse inside cell delegates
        // (width 0 + clip hides everything), while the same
        // call works in the header delegate.
        width: (column === 0 ? host.colWidths[0] : column === 1 ? host.colWidths[1] : host.meaningWidth) - 8
        height: parent.height
        anchors.centerIn: parent
        // Text centers vertically so single-line rows
        // never drift up or down.
        topPadding: 0
        bottomPadding: 0
        leftPadding: 0
        rightPadding: 0
        verticalAlignment: TextEdit.AlignVCenter
        clip: true
        readOnly: true
        selectByMouse: false
        cursorVisible: false
        activeFocusOnPress: false
        font: Qt.font({
            family: Sh.Theme.fontSans,
            pointSize: 10 * Sh.Theme.uiScale
        })
        color: row === host.currentRow ? Sh.Theme.primaryForeground : Sh.Theme.foreground
        // Text-selection fill inverts on the current row
        // (Widgets selectionFill parity): the row fill is
        // already the accent, so a plain accent selection
        // would be invisible there. The visible fill is
        // the full-height overlay rect above; the native
        // selection paint stays transparent. Selected glyphs
        // invert against the overlay fill: primaryForeground
        // (white) on the orange fill, orange ink on the
        // white inverse fill of the current row.
        selectionColor: "transparent"
        selectedTextColor: row === host.currentRow ? (Sh.Theme.dark ? "#92400E" : "#78350F") : Sh.Theme.primaryForeground
        textFormat: TextEdit.RichText
        // Single-line cells (Widgets delegate parity):
        // overflow clips, the article pane has the full text.
        wrapMode: TextEdit.NoWrap
        opacity: column === 0 && shaped.kanaOnly ? 0.55 : 1.0
        text: {
            if (shaped.headingHtml === undefined)
                return ""
            if (column === 0)
                return shaped.headingHtml
            if (column === 1)
                return shaped.readingHtml
            return shaped.meaningHtml
        }
    }
    MouseArea {
        id: cellMouse
        anchors.fill: parent
        acceptedButtons: Qt.LeftButton
        // Never hand the drag to the Flickable: a drag
        // past threshold selects text, it must not start a
        // scroll (the view is non-interactive anyway).
        preventStealing: true
        // Hover over meaning tags shows their tips.
        hoverEnabled: true
        // I-beam over the selectable heading/reading cells
        // (Widgets updateCursor parity); arrow elsewhere.
        cursorShape: column <= 1 ? Qt.IBeamCursor : Qt.ArrowCursor
        property int anchorPos: -1
        property real pressX: 0
        property real pressY: 0
        property bool dragged: false
        // Selectable heading/reading cells (copy parity):
        // one MouseArea owns press/drag/dblclick while the
        // TextEdit below only renders. Press selects the
        // row at once; a drag past threshold selects text
        // (positionAt mapped into the cell text); release
        // focuses it so Ctrl+C copies; double-click still
        // opens the kanji dialog.
        onPressed: mouse => {
            host.ui.select_row(row)
            host.saveWidths()
            host.rowSelected(row)
            host.pressed()
            host.hideTagTip()
            // The previously selected cell may belong to a
            // reset-away delegate; never let a dead object
            // abort the press.
            try {
                if (host.selectedCell !== null && host.selectedCell !== cellText)
                    host.selectedCell.deselect()
            } catch (e) {}
            cellText.deselect()
            host.selectedCell = null
            anchorPos = -1
            dragged = false
            pressX = mouse.x
            pressY = mouse.y
        }
        function textPos(mx, my) {
            // Clamp y into the text block: positionAt above
            // the line resolves to 0 regardless of x, so a
            // drag starting in the cell's top/bottom padding
            // would anchor at the wrong end. Selection is an
            // x-only gesture (Widgets indexAtX parity).
            let ly = Math.max(2, Math.min(cellText.height - 2, my - cellText.y))
            let p = cellText.positionAt(mx - cellText.x, ly)
            if (p < 0)
                p = mx - cellText.x < 0 ? 0 : cellText.length
            return Math.max(0, Math.min(cellText.length, p))
        }
        onPositionChanged: mouse => {
            if (!pressed) {
                // Meaning-column tag tooltips (RunLabel
                // parity): the shaper's spans resolve the
                // tag under the cursor.
                if (column === 2 && shaped.tagSpans !== undefined)
                    host.hoverTagTip(cellText, shaped.tagSpans, cellMouse, mouse.x, mouse.y)
                return
            }
            if (column > 1)
                return
            if (!dragged && Math.abs(mouse.x - pressX) + Math.abs(mouse.y - pressY) < 4)
                return
            if (anchorPos < 0)
                anchorPos = textPos(pressX, pressY)
            dragged = true
            host.selectedCell = cellText
            let cur = textPos(mouse.x, mouse.y)
            cellText.select(Math.min(anchorPos, cur), Math.max(anchorPos, cur))
        }
        onReleased: mouse => {
            if (dragged)
                cellText.forceActiveFocus()
            dragged = false
        }
        onExited: host.hideTagTip()
        onClicked: {
            host.ui.select_row(row)
            host.saveWidths()
            host.rowSelected(row)
            dragged = false
        }
        onDoubleClicked: mouse => {
            host.ui.select_row(row)
            host.rowSelected(row)
            cellText.deselect()
            if (host.wordMode) {
                let h = shaped.heading !== undefined ? shaped.heading : ""
                host.openWord(h)
                return
            }
            // Kanji dialog for the character under the
            // cursor only; kana/latin yields nothing (the
            // backend/dialog filter rejects non-kanji).
            let ch = host.kanjiAtGlobal(cellMouse.mapToGlobal(mouse.x, mouse.y))
            if (ch !== "")
                host.openKanji(ch)
        }
    }
}
