// Kanji hover card (KanjiTooltip parity): big glyph left,
// meanings/Kun/ON right, rule, Strokes/Radical row, grade/JLPT
// foot row. Shown after a 200 ms hover, dismissed 400 ms after
// leave (controller-owned timing).
//
// The surface is a shadcn HoverCard (popover styling, fade/zoom)
// confined to the main window (item popup, clips at the window
// edge), anchored to a small trigger item the controller
// positions at the cursor: KanjiHover resolves the character
// under the point in global coordinates and calls
// showFor(ch, gx, gy); this card maps the point into its parent
// (clamped so the card fits the window) and lets HoverCard own
// the popup. HoverCard's own delays are zeroed — it opens as
// soon as the visible trigger sits under the resting pointer.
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

    // Grade caption (KanjiInfo::gradeName parity): category by
    // number range, raw number kept; hyphens when ungraded.
    function gradeText() {
        if (!info || info.grade <= 0)
            return "Grade: -"
        let g = info.grade
        let name = (g >= 1 && g <= 6) ? "Kyouiku" : g === 8 ? "Jouyou" : (g === 9 || g === 10) ? "Jinmeiyou" : "Grade"
        return name + ": " + g
    }

    // Global screen point in (the controller already resolves in
    // global coordinates). Non-kanji never opens a card.
    function showFor(ch, gx, gy) {
        let ok = isKanji(ch)
        info = ok ? cardBackend.card_for(ch) : null
        if (!ok || info === null || info.character === "") {
            close()
            return
        }
        glyph = ch
        if (parent) {
            let p = parent.mapFromGlobal(gx, gy)
            // Confine the card to the window with edge padding:
            // centered popup on a 24px anchor overhangs by
            // (cardWidth-24)/2 each side; clamp the anchor, and
            // flip above the trigger when the card would cross
            // the bottom padding edge.
            let pad = 8 * Sh.Theme.uiScale
            let half = (shadcnCard.cardWidth - width) / 2
            let lo = half + pad
            let hi = parent.width - half - width - pad
            root.x = Math.round(hi >= lo ? Math.max(lo, Math.min(p.x, hi)) : p.x)
            let cardH = cardCol.implicitHeight + 2 * Sh.Theme.space2_5
            if (p.y + height + shadcnCard.sideOffset + cardH + pad <= parent.height) {
                shadcnCard.side = Sh.HoverCard.Side.BottomEdge
                // Card top = root.y + height + sideOffset; p.y-20
                // puts it 20px below the tip (p.y-12).
                root.y = Math.round(p.y - 20)
            } else {
                shadcnCard.side = Sh.HoverCard.Side.TopEdge
                // Popup bottom in parent coords is
                // root.y + height - sideOffset; the tip sits at
                // p.y - 12 (controller +12). Lift the anchor so
                // the card ends just above the tip, not at the
                // bottom edge far below it.
                root.y = Math.round(Math.max(cardH + shadcnCard.sideOffset + pad - height, p.y - 36))
            }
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
        // Tooltip must not receive mouse events: input passes
        // through to the table/article beneath (the controller
        // owns show/hide timing; the card's own hover probes
        // are disabled with the subtree).
        enabled: false
        delay: 0
        closeDelay: 0
        cardWidth: 400
        side: Sh.HoverCard.Side.BottomEdge

        ColumnLayout {
            id: cardCol
            spacing: 0
            // Confined to the card: content width is the popup's
            // available width (cardWidth minus padding), so
            // long readings/meanings wrap instead of overflowing.
            width: shadcnCard.availableWidth

            RowLayout {
                Layout.fillWidth: true
                spacing: Sh.Theme.space3

                Label {
                    text: root.glyph
                    font: Qt.font({
                        family: Sh.Theme.fontSans,
                        pointSize: 30 * Sh.Theme.uiScale
                    })
                    color: Sh.Theme.foreground
                    horizontalAlignment: Text.AlignHCenter
                    verticalAlignment: Text.AlignVCenter
                    Layout.alignment: Qt.AlignCenter
                }
                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: Sh.Theme.space0_5
                    Label {
                        visible: root.info !== null && root.info.meanings.length > 0
                        text: root.info ? root.info.meanings.slice(0, 3).join(", ") : ""
                        font: Qt.font({
                            family: Sh.Theme.fontSans,
                            pointSize: 10 * Sh.Theme.uiScale
                        })
                        color: Sh.Theme.foreground
                        wrapMode: Text.Wrap
                        Layout.fillWidth: true
                    }
                    RowLayout {
                        visible: root.info !== null && root.info.kun.length > 0
                        Layout.fillWidth: true
                        spacing: Sh.Theme.space1_5
                        Label {
                            text: "Kun:"
                            font: Qt.font({
                                family: Sh.Theme.fontSans,
                                pointSize: 10 * Sh.Theme.uiScale
                            })
                            color: Sh.Theme.mutedForeground
                        }
                        Label {
                            text: root.info ? root.info.kun.join("、") : ""
                            font: Qt.font({
                                family: Sh.Theme.fontSans,
                                pointSize: 10 * Sh.Theme.uiScale
                            })
                            color: Sh.Theme.foreground
                            wrapMode: Text.Wrap
                            Layout.fillWidth: true
                        }
                    }
                    RowLayout {
                        visible: root.info !== null && root.info.on.length > 0
                        Layout.fillWidth: true
                        spacing: Sh.Theme.space1_5
                        Label {
                            text: "ON:"
                            font: Qt.font({
                                family: Sh.Theme.fontSans,
                                pointSize: 10 * Sh.Theme.uiScale
                            })
                            color: Sh.Theme.mutedForeground
                        }
                        Label {
                            text: root.info ? root.info.on.join("、") : ""
                            font: Qt.font({
                                family: Sh.Theme.fontSans,
                                pointSize: 10 * Sh.Theme.uiScale
                            })
                            color: Sh.Theme.foreground
                            wrapMode: Text.Wrap
                            Layout.fillWidth: true
                        }
                    }
                }
            }
            Rectangle {
                Layout.fillWidth: true
                Layout.preferredHeight: 1
                Layout.topMargin: Sh.Theme.space2
                Layout.bottomMargin: Sh.Theme.space2
                color: Sh.Theme.border
            }
            RowLayout {
                Layout.fillWidth: true
                spacing: Sh.Theme.space1_5
                Label {
                    text: "Strokes:"
                    font: Qt.font({
                        family: Sh.Theme.fontSans,
                        pointSize: 10 * Sh.Theme.uiScale
                    })
                    color: Sh.Theme.mutedForeground
                }
                Label {
                    text: root.info ? String(root.info.strokes) : ""
                    font: Qt.font({
                        family: Sh.Theme.fontSans,
                        pointSize: 10 * Sh.Theme.uiScale
                    })
                    color: Sh.Theme.foreground
                }
                Label {
                    text: "Radical:"
                    font: Qt.font({
                        family: Sh.Theme.fontSans,
                        pointSize: 10 * Sh.Theme.uiScale
                    })
                    color: Sh.Theme.mutedForeground
                }
                Label {
                    text: root.info && root.info.radical > 0 ? String(root.info.radical) : "-"
                    font: Qt.font({
                        family: Sh.Theme.fontSans,
                        pointSize: 10 * Sh.Theme.uiScale
                    })
                    color: Sh.Theme.foreground
                }
                Label {
                    text: root.info ? root.info.radicalGlyph : ""
                    font: Qt.font({
                        family: Sh.Theme.fontSans,
                        pointSize: 10 * Sh.Theme.uiScale
                    })
                    color: Sh.Theme.foreground
                }
                Item {
                    Layout.fillWidth: true
                }
            }
            RowLayout {
                Layout.fillWidth: true
                spacing: Sh.Theme.space1_5
                Layout.topMargin: Sh.Theme.space0_5
                Label {
                    text: root.gradeText()
                    font: Qt.font({
                        family: Sh.Theme.fontSans,
                        pointSize: 10 * Sh.Theme.uiScale
                    })
                    color: Sh.Theme.foreground
                }
                Label {
                    text: "JLPT:"
                    font: Qt.font({
                        family: Sh.Theme.fontSans,
                        pointSize: 10 * Sh.Theme.uiScale
                    })
                    color: Sh.Theme.mutedForeground
                }
                Label {
                    text: root.info && root.info.jlpt > 0 ? String(root.info.jlpt) : "-"
                    font: Qt.font({
                        family: Sh.Theme.fontSans,
                        pointSize: 10 * Sh.Theme.uiScale
                    })
                    color: Sh.Theme.foreground
                }
                Item {
                    Layout.fillWidth: true
                }
            }
            Label {
                text: "Double-click to open details"
                font: Qt.font({
                    family: Sh.Theme.fontSans,
                    pointSize: 10 * Sh.Theme.uiScale
                })
                color: Sh.Theme.mutedForeground
                Layout.topMargin: Sh.Theme.space1_5
            }
        }
    }
}
