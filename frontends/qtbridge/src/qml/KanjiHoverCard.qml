// Kanji hover card (KanjiTooltip + KanjiHover): glyph,
// readings/meanings, ON/Kun, stroke count, grade/JLPT.
//
// The surface is a shadcn HoverCard (popover styling, fade/zoom)
// confined to the main window (item popup, clips at the window
// edge), anchored to a small trigger item the controller
// positions at the cursor: KanjiHover resolves the character under the point
// in global coordinates and calls showFor(ch, gx, gy); this card
// maps the point into its parent and lets HoverCard own the
// popup. Timing stays with the controller (200 ms show delay,
// 400 ms grace), so HoverCard's own delay/closeDelay are zeroed
// — it opens as soon as the (visible) trigger sits under the
// resting pointer and closes when the controller hides it.
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Shadcn as Sh

Item {
    id: root
    width: 24
    height: 24
    visible: false
    z: 1000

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
        if (parent) {
            var p = parent.mapFromGlobal(gx, gy)
            // Confine the card to the window: centered popup on
            // a 24px anchor overhangs by (cardWidth-24)/2 each
            // side; clamp the anchor, and flip above the
            // trigger when the card would cross the bottom edge.
            var half = (shadcnCard.cardWidth - width) / 2
            var lo = half
            var hi = parent.width - half - width
            root.x = Math.round(hi >= lo ? Math.max(lo, Math.min(p.x, hi)) : p.x)
            var cardH = cardCol.implicitHeight + 2 * Sh.Theme.space2_5
            shadcnCard.side = (p.y + height + shadcnCard.sideOffset + cardH > parent.height)
                              ? Sh.HoverCard.Side.TopEdge : Sh.HoverCard.Side.BottomEdge
            root.y = Math.round(p.y)
        }
        visible = true
        shadcnCard.openCard()
    }

    function close() {
        shadcnCard.closeCard()
        visible = false
    }

    Sh.HoverCard {
        id: shadcnCard
        delay: 0
        closeDelay: 0
        cardWidth: 300
        side: Sh.HoverCard.Side.BottomEdge

        ColumnLayout {
            id: cardCol
            spacing: 2
            // Confined to the card: content width is the popup's
            // available width (cardWidth minus padding), so
            // long readings/meanings wrap instead of overflowing.
            width: shadcnCard.availableWidth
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
            }
            Label {
                visible: root.info !== null
                text: root.info ? ("Kun: " + root.info.kun.join("、")) : ""
                font: Qt.font({family: Sh.Theme.fontSans, pointSize: 10 * Sh.Theme.uiScale})
                color: Sh.Theme.mutedForeground
            }
            Label {
                visible: root.info !== null
                text: root.info ? ("Strokes: " + root.info.strokes + "  Grade: " + (root.info.grade > 0 ? root.info.grade : "-") + "  JLPT: " + (root.info.jlpt > 0 ? root.info.jlpt : "-")) : ""
                font: Qt.font({family: Sh.Theme.fontSans, pointSize: 10 * Sh.Theme.uiScale})
                color: Sh.Theme.mutedForeground
            }
        }
    }
}
