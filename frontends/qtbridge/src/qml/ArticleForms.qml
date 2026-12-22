// Article forms row (extracted from ArticlePane): caption
// and the substring-selectable forms text (global-range tint
// slice, body-font measure). Kanji in the heading open the
// kanji dialog on double-click (in the heading block);
// caption and content are separate labels so the hover
// resolver only sees kanji-bearing text. `host` is the
// ArticlePane root; `flick` is its article Flickable;
// `theme` mirrors the host theme. The inner item/label are
// aliased as `formsWrap`/`formsLabel` for the pane's
// segment geometry and hover resolution.
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

RowLayout {
    property var host
    property var theme
    property var flick
    property alias formsWrap: formsItem
    property alias formsLabel: formsText

    visible: host.article !== null && host.article.kanji.length > 0
    Layout.fillWidth: true

    FontMetrics { id: bodyFm; font: theme ? theme.bodyFont : undefined }

    Label {
        text: "Forms:"
        font: theme ? theme.bodyFont : undefined
        color: theme ? theme.fontSecondaryColor : undefined
    }
    // Substring-selectable forms text (global-range
    // tint slice, body-font measure).
    Item {
        id: formsItem
        Layout.fillWidth: true
        implicitHeight: formsLabel.implicitHeight
        Rectangle {
            visible: host.localRangeFor("forms", 0).from >= 0
            x: host.xForIndex(formsLabel.text, Math.max(0, host.localRangeFor("forms", 0).from), bodyFm)
            width: host.xForIndex(formsLabel.text, host.localRangeFor("forms", 0).to, bodyFm) - x
            y: 0
            height: parent.height
            color: theme ? theme.accentColor : "transparent"
            opacity: 0.35
        }
        Label {
            id: formsText
            width: parent.width
            text: host.article ? host.article.kanji.join("、") : ""
            font: theme ? theme.bodyFont : undefined
            color: theme ? theme.fontSecondaryColor : undefined
            wrapMode: Text.Wrap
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
                var p = mapToItem(flick.contentItem, mouse.x, mouse.y)
                host.dragStartAt(p.x, p.y)
            }
            onPositionChanged: mouse => {
                if (!pressed || host.article === null)
                    return
                if (!dragged && Math.abs(mouse.x - pressX) + Math.abs(mouse.y - pressY) < 4)
                    return
                dragged = true
                var p = mapToItem(flick.contentItem, mouse.x, mouse.y)
                host.dragMovedTo(p.x, p.y)
            }
            onClicked: {
                if (dragged)
                    dragged = false
                else
                    host.clearSelection()
            }
        }
    }
}
