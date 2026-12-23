// Kanji hover card (KanjiTooltip + KanjiHover): glyph,
// readings/meanings, ON/Kun, stroke count, grade/JLPT. Shown after
// a 200 ms hover, dismissed 400 ms after leave.
//
// A real tooltip window (Qt.ToolTip, like Widgets'
// QToolTip::showText): frameless, focus-free, and allowed to
// overflow the application window instead of being squeezed
// inside it like a Popup would be. Surface styling follows the
// shadcn popover (radiusLg, popover fill, border).
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Shadcn as Sh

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
        radius: Sh.Theme.radiusLg
        border.width: 1
        border.color: Sh.Theme.border
        color: Sh.Theme.popover

        ColumnLayout {
            id: cardCol
            anchors.fill: parent
            anchors.margins: 8
            spacing: 2
            Label {
                text: root.glyph
                font.pointSize: 28
                color: Sh.Theme.foreground
            }
            Label {
                visible: root.info !== null
                text: root.info ? root.info.meanings.slice(0, 3).join(", ") : ""
                font: Qt.font({family: Sh.Theme.fontSans, pointSize: 10 * Sh.Theme.uiScale})
                color: Sh.Theme.foreground
                wrapMode: Text.Wrap
                Layout.fillWidth: true
            }
            Label {
                visible: root.info !== null
                text: root.info ? ("ON: " + root.info.on.join("、")) : ""
                font: Qt.font({family: Sh.Theme.fontSans, pointSize: 10 * Sh.Theme.uiScale})
                color: Sh.Theme.mutedForeground
                wrapMode: Text.Wrap
                Layout.fillWidth: true
            }
            Label {
                visible: root.info !== null
                text: root.info ? ("Kun: " + root.info.kun.join("、")) : ""
                font: Qt.font({family: Sh.Theme.fontSans, pointSize: 10 * Sh.Theme.uiScale})
                color: Sh.Theme.mutedForeground
                wrapMode: Text.Wrap
                Layout.fillWidth: true
            }
            Label {
                visible: root.info !== null
                text: root.info ? ("Strokes: " + root.info.strokes + "  Grade: " + (root.info.grade > 0 ? root.info.grade : "-") + "  JLPT: " + (root.info.jlpt > 0 ? root.info.jlpt : "-")) : ""
                font: Qt.font({family: Sh.Theme.fontSans, pointSize: 10 * Sh.Theme.uiScale})
                color: Sh.Theme.mutedForeground
                wrapMode: Text.Wrap
                Layout.fillWidth: true
            }
        }
    }
}
