// Article forms row (extracted from ArticlePane): caption
// and the substring-selectable forms text (global-range tint
// slice, body-font measure). Kanji in the heading open the
// kanji dialog on double-click (in the heading block);
// caption and content are separate labels so the hover
// resolver only sees kanji-bearing text. `host` is the
// ArticlePane root; `flick` is its article Flickable;
// The inner item/label are
// aliased as `formsWrap`/`formsLabel` for the pane's
// segment geometry and hover resolution.
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Shadcn as Sh

ColumnLayout {
    property var host
    property var flick
    property alias formsWrap: formsItem
    property alias formsLabel: formsText

    visible: host.article !== null && host.article.kanji.length > 0
    Layout.fillWidth: true

    Label {
        text: "Forms:"
        font: Qt.font({
            family: Sh.Theme.fontSans,
            pointSize: 10 * Sh.Theme.uiScale
        })
        color: Sh.Theme.mutedForeground
    }
    // Substring-selectable forms text (global-range
    // tint slice, body-font measure).
    Item {
        id: formsItem
        Layout.fillWidth: true
        implicitHeight: formsText.implicitHeight
        TextEdit {
            id: formsText
            width: parent.width
            // One form per line (matches the copy text).
            text: host.article ? host.article.kanji.join("\n") : ""
            font: Qt.font({
                family: Sh.Theme.fontSans,
                pointSize: 10 * Sh.Theme.uiScale
            })
            color: Sh.Theme.mutedForeground
            wrapMode: Text.Wrap
            readOnly: true
            selectByMouse: false
            cursorVisible: false
            activeFocusOnPress: false
            selectionColor: Sh.Theme.primary
            selectedTextColor: "white"
        }
        MouseArea {
            anchors.fill: parent
            cursorShape: Qt.IBeamCursor
            preventStealing: true
            property real pressX: 0
            property real pressY: 0
            property bool dragged: false
            onPressed: mouse => {
                pressX = mouse.x
                pressY = mouse.y
                dragged = false
                let p = mapToItem(flick.contentItem, mouse.x, mouse.y)
                host.dragStartAt(p.x, p.y)
            }
            onPositionChanged: mouse => {
                if (!pressed || host.article === null)
                    return
                if (!dragged && Math.abs(mouse.x - pressX) + Math.abs(mouse.y - pressY) < 4)
                    return
                dragged = true
                let p = mapToItem(flick.contentItem, mouse.x, mouse.y)
                host.dragMovedTo(p.x, p.y)
            }
            onClicked: {
                if (dragged)
                    dragged = false
                else
                    host.clearSelection()
            }
            onDoubleClicked: mouse => {
                let k = host.kanjiAtGlobal(mapToGlobal(mouse.x, mouse.y))
                if (k !== "") {
                    host.clearSelection()
                    host.openKanji(k)
                }
            }
        }
    }
}
