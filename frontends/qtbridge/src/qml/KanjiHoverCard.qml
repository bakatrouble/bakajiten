// Kanji hover card port (KanjiTooltip + KanjiHover): glyph,
// readings/meanings, ON/Kun, stroke count, grade/JLPT. Shown after
// a 200 ms hover, dismissed 400 ms after leave.
//
// A real tooltip window (Qt.ToolTip, like Widgets'
// QToolTip::showText): frameless, focus-free, and allowed to
// overflow the application window instead of being squeezed
// inside it like a Popup would be.
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Window {
    id: root
    flags: Qt.ToolTip | Qt.FramelessWindowHint | Qt.WindowStaysOnTopHint
    visible: false
    color: "transparent"
    width: 300
    height: cardCol.implicitHeight + 16

    property var info: null
    property string glyph: ""
    property var cardBackend
    property var theme

    // Kanji-only filter shared with the controller: kana, latin
    // and digits never open a card, even when the bank holds a
    // record for them.
    function isKanji(ch) {
        try {
            return cardBackend.is_kanji(ch) === true
        } catch (e) {
            return false
        }
    }

    // Global screen point in (the controller already resolves in
    // global coordinates). Non-kanji never opens a card.
    function showFor(ch, gx, gy) {
        var ok = isKanji(ch)
        info = ok ? cardBackend.card_for(ch) : null
        if (!ok || info === null || info.character === "") {
            close()
            return
        }
        glyph = ch
        root.x = Math.round(gx + 12)
        root.y = Math.round(gy + 12)
        visible = true
    }

    function close() {
        visible = false
    }

    Rectangle {
        anchors.fill: parent
        radius: theme ? theme.radius : 3
        border.width: theme ? theme.borderWidth : 1
        border.color: theme ? theme.strokeColor : "gray"
        color: theme ? theme.popupColor : "white"

        ColumnLayout {
            id: cardCol
            anchors.fill: parent
            anchors.margins: 8
            spacing: 2
            Label {
                text: root.glyph
                font.pointSize: 28
                color: theme ? theme.fontPrimaryColor : "black"
            }
            Label {
                visible: root.info !== null
                text: root.info ? root.info.meanings.slice(0, 3).join(", ") : ""
                font: theme ? theme.bodyFont : undefined
                color: theme ? theme.fontPrimaryColor : "black"
                wrapMode: Text.Wrap
                Layout.fillWidth: true
            }
            Label {
                visible: root.info !== null
                text: root.info ? ("ON: " + root.info.on.join("、")) : ""
                font: theme ? theme.bodyFont : undefined
                color: theme ? theme.fontSecondaryColor : "gray"
            }
            Label {
                visible: root.info !== null
                text: root.info ? ("Kun: " + root.info.kun.join("、")) : ""
                font: theme ? theme.bodyFont : undefined
                color: theme ? theme.fontSecondaryColor : "gray"
            }
            Label {
                visible: root.info !== null
                text: root.info ? ("Strokes: " + root.info.strokes + "  Grade: " + (root.info.grade > 0 ? root.info.grade : "-") + "  JLPT: " + (root.info.jlpt > 0 ? root.info.jlpt : "-")) : ""
                font: theme ? theme.bodyFont : undefined
                color: theme ? theme.fontSecondaryColor : "gray"
            }
        }
    }
}
