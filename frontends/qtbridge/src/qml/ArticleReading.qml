// Article reading line (extracted from ArticlePane): the
// wrapper always takes the reading line's height when an
// article is shown; the label itself hides when reading ==
// heading, so the senses below never jump between entries.
// `host` is the ArticlePane root (global drag selection);
// `flick` is its article Flickable; `theme` mirrors the host
// theme. The TextEdit is aliased as `readingLabel` for the
// pane's manual selection drive and hover resolution.
import QtQuick
import QtQuick.Layouts

Item {
    id: readWrap
    property var host
    property var theme
    property var flick
    property alias readingLabel: readingEdit

    Layout.fillWidth: true
    implicitHeight: readingLabel.implicitHeight
    visible: host.article !== null

    TextEdit {
        id: readingEdit
        // Reading line parity: hidden when identical to the heading.
        visible: host.article !== null && host.article.reading !== host.article.heading
        text: host.article ? host.article.reading : ""
        font: theme ? theme.bodyFont : undefined
        color: theme ? theme.fontPrimaryColor : undefined
        opacity: 0.8
        wrapMode: Text.Wrap
        width: parent.width
        readOnly: true
        // Manual-drive selection (ResultsTable parity):
        // native selectByMouse mis-anchors presses at the
        // very first pixel, so the child MouseArea below
        // owns press/drag and drives the global range
        // (readingIndexAt clamps edges: at or left of
        // the first pixel is 0).
        selectByMouse: false
        cursorVisible: false
        activeFocusOnPress: false
        selectionColor: theme ? theme.accentColor : undefined
        selectedTextColor: theme ? theme.whiteColor : undefined
        // Overlay selection drive (copy parity): a drag
        // past threshold feeds the global range (spans
        // blocks; syncReading paints this line);
        // double-click selects the whole short line.
        MouseArea {
            anchors.fill: parent
            acceptedButtons: Qt.LeftButton
            cursorShape: Qt.IBeamCursor
            // The flickable must not steal the drag
            // (ResultsTable cell parity): the drag owns
            // press/drag/dblclick, wheel still scrolls.
            preventStealing: true
            property real pressX: 0
            property real pressY: 0
            property bool dragged: false
            onPressed: mouse => {
                dragged = false
                pressX = mouse.x
                pressY = mouse.y
                var p = mapToItem(flick.contentItem, mouse.x, mouse.y)
                host.dragStartAt(p.x, p.y)
            }
            onPositionChanged: mouse => {
                if (!pressed)
                    return
                if (!dragged && Math.abs(mouse.x - pressX) + Math.abs(mouse.y - pressY) < 4)
                    return
                dragged = true
                var p = mapToItem(flick.contentItem, mouse.x, mouse.y)
                host.dragMovedTo(p.x, p.y)
            }
            onClicked: {
                // Release after a drag also emits clicked:
                // never wipe the drag selection, only a
                // plain click clears.
                if (dragged) {
                    dragged = false
                    return
                }
                host.clearSelection()
            }
            onDoubleClicked: {
                var seg = host.segByKind("reading", 0)
                if (seg !== null)
                    host.setSelectionGlobal(seg.start, seg.end)
                readingLabel.forceActiveFocus()
            }
        }
    }
}
