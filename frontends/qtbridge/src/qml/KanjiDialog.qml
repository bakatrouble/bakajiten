// Modeless kanji dialog port (KanjiDialog.ui): Info tab with the
// stroke-order diagram + detail rows + playback controls, Words
// tab, Parts / Part of strips. Hosted on Sh.Dialog as a non-modal
// popup (the old top-level Window was modeless too); the header
// close button replaces the window chrome, Esc closes via the
// shortcut below, and opening raises the popup by itself.
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtQuick.Effects
import Shadcn as Sh

Sh.Dialog {
    id: root
    // KanjiDialog::setCharacter title (stroke count + radical).
    title: info ? ("Kanji information - Stroke count: " + info.strokes + " Radical: " + (info.radical > 0 ? (info.radical + " (" + info.radicalGlyph + ")") : "-")) : "Kanji"
    // Minimum width follows the content (diagram/details row
    // and playback controls) at the UI scale, like the other
    // dialogs: fonts and button sizes grow with uiScale and
    // would overflow a fixed 800px width.
    readonly property real contentMinWidth: Math.max(800 * Sh.Theme.uiScale, dialogLayout.implicitWidth + 2 * Sh.Theme.space4)
    width: contentMinWidth
    // A manual resize breaks the width binding; reassert the
    // floor so the popup cannot collapse below its content.
    onWidthChanged: {
        if (width < contentMinWidth)
            width = contentMinWidth
    }
    height: 570
    modal: false
    popupType: Popup.Window
    closePolicy: Popup.CloseOnEscape
    showHeader: false
    cornerRadius: 0
    // Surface follows bgColor (Main binds Sh.Theme.background);
    // chrome (radius/ring/shadow) mirrors Shadcn Dialog's own.
    background: Rectangle {
        color: root.bgColor
        radius: 0
        border.width: Sh.Theme.overlayRingWidth
        border.color: Sh.Theme.overlayRing
        // Bleed into QPA window-decoration margins (see Dialog).
        Rectangle {
            anchors.fill: parent
            anchors.margins: -64
            color: parent.color
            z: -1
        }
        layer.enabled: false
        layer.effect: MultiEffect {
            autoPaddingEnabled: true
            shadowEnabled: false
            shadowColor: Sh.Theme.shadowColor
            shadowBlur: Sh.Theme.shadowBlur
            shadowVerticalOffset: Sh.Theme.shadowOffset
        }
    }

    property var kanji
    property var dict
    property var recog
    property var words
    property var shaper
    property color bgColor: Sh.Theme.background
    signal wordRequested(string text)

    onVisibleChanged: {
        if (!visible)
            dialogHover.hideNow()
    }

    property var info: null

    // Window-level kanji hover (KanjiHover parity): one shared
    // card for the Words table and the three strips.
    KanjiHover {
        id: dialogHover
        card: dialogHoverCard
        surfaces: [dialogLists.partsModel, dialogLists.partOfModel, wordsModel]
    }
    KanjiHoverCard {
        id: dialogHoverCard
        cardBackend: root.kanji
    }

    Shortcut {
        sequences: ["Esc"]
        onActivated: root.visible = false
    }

    function openFor(ch) {
        // No kanji under the cursor (kana/latin/no record):
        // nothing opens (Widgets kanjiAt parity). first_kanji
        // alone passes latin letters (KanjiVG ships them), so
        // the kanji-only filter applies on top.
        let target = kanji.first_kanji(ch)
        if (target === "" || !kanji.is_kanji(target))
            return
        kanji.open(ch)
        info = kanji.info
        // Parts enable rule (KanjiDialog parity): only when the
        // character decomposes into other parts.
        let decomposable = info !== null && info.parts.length > 0 && !(info.parts.length === 1 && info.parts[0] === info.character)
        dialogLists.partsItem.enabled = decomposable
        if (!decomposable)
            dialogLists.partsItem.expanded = false
        dialogLists.partOfModel.refresh()
        if (kanji.character !== "")
            words.load(kanji.character, 50, dict ? dict.scopeIndex : 0)
        // Centered on open (was anchors.centerIn); explicit
        // position lets strip bumps extend downward only.
        if (parent) {
            root.x = Math.round((parent.width - width) / 2)
            root.y = Math.round((parent.height - height) / 2)
        }
        visible = true
    }

    // Info block (KanjiDialog parity): one rich-text block,
    // caption run (dim, bold) plus value run per detail row;
    // rows compiled in Rust (kanji_details), captions mapped
    // here by key like the C++ switch.
    function captionFor(key) {
        switch (key) {
        case "Meaning":
            return "Meanings:"
        case "On":
            return "ON readings:"
        case "Kun":
            return "Kun readings:"
        case "Nanori":
            return "Nanori:"
        case "Chinese":
            return "Chinese:"
        case "Korean":
            return "Korean:"
        case "Vietnamese":
            return "Vietnamese:"
        case "Strokes":
            return "Strokes:"
        case "Grade":
            return "Grade:"
        case "Jlpt":
            return "JLPT:"
        case "Frequency":
            return "Frequency:"
        case "Radical":
            return "Radical:"
        case "RadicalNames":
            return "Radical names:"
        case "Unicode":
            return "Unicode:"
        case "Jis0208":
            return "JIS X0208:"
        case "Jis0212":
            return "JIS X0212:"
        case "Jis0213":
            return "JIS X0213:"
        case "Jis0208Refs":
            return "JIS X0208 refs:"
        case "Skip":
            return "SKIP:"
        case "FourCorner":
            return "Four corner:"
        case "Deroo":
            return "De Roo:"
        case "ShDesc":
            return "SH:"
        case "Nelson":
            return "Nelson:"
        case "Njecd":
            return "NJECD:"
        case "Oneill":
            return "O'Neill:"
        case "DerooVariant":
            return "De Roo refs:"
        case "ShRefs":
            return "SH refs:"
        default:
            return key + ":"
        }
    }
    function escHtml(s) {
        return String(s || "").replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;")
    }
    function buildInfoHtml() {
        if (root.info === null || root.info.details === undefined)
            return ""
        let dim = Sh.Theme.mutedForeground.toString()
        let body = Sh.Theme.foreground.toString()
        let out = ""
        for (let i = 0; i < root.info.details.length; i++) {
            let d = root.info.details[i]
            if (i > 0)
                out += "<br>"
            out += "<span style=\"color:" + dim + ";font-weight:bold\">" + escHtml(captionFor(d.key)) + " </span>"
            out += "<span style=\"color:" + body + "\">" + escHtml(d.value) + "</span>"
        }
        return out
    }

    ColumnLayout {
        id: dialogLayout
        anchors.fill: parent
        // Forward every move to the shared hover controller.
        HoverHandler {
            id: dialogHoverHandler
            onPointChanged: {
                dialogHover.resolve(dialogLayout.mapToGlobal(point.position.x, point.position.y))
            }
            onHoveredChanged: {
                if (!hovered)
                    dialogHover.leftWindow()
            }
        }
        Sh.Tabs {
            id: tabs
            Layout.fillWidth: true
            Sh.TabButton {
                text: "Info"
            }
            Sh.TabButton {
                text: "Words"
            }
        }
        StackLayout {
            Layout.fillWidth: true
            Layout.fillHeight: true
            currentIndex: tabs.currentIndex

            RowLayout {
                // Info tab: diagram + details, controls below.
                ColumnLayout {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    RowLayout {
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        KanjiStrokeView {
                            id: strokeView
                            objectName: "strokeView"
                            Layout.fillWidth: true
                            Layout.fillHeight: true
                            Layout.preferredWidth: 320 * Sh.Theme.uiScale
                            Layout.preferredHeight: 320
                            strokes: kanji.strokes
                            speed: speedSlider.value
                        }
                        Flickable {
                            Layout.fillWidth: true
                            Layout.fillHeight: true
                            // Without a preferred width the flickable
                            // collapses to zero in the row (the stroke
                            // view's preferred width wins everything).
                            Layout.preferredWidth: 280 * Sh.Theme.uiScale
                            clip: true
                            boundsBehavior: Flickable.StopAtBounds
                            contentWidth: width
                            contentHeight: detailsCol.implicitHeight
                            ScrollBar.vertical: ScrollBar {}
                            ColumnLayout {
                                id: detailsCol
                                width: parent.width
                                spacing: 0
                                // One selectable rich-text block
                                // (RunLabel parity): dim bold
                                // captions, body values, per row.
                                TextEdit {
                                    Layout.fillWidth: true
                                    text: root.info ? root.buildInfoHtml() : ""
                                    textFormat: TextEdit.RichText
                                    wrapMode: TextEdit.Wrap
                                    readOnly: true
                                    font: Qt.font({
                                        family: Sh.Theme.fontSans,
                                        pointSize: 10 * Sh.Theme.uiScale
                                    })
                                    color: Sh.Theme.foreground
                                    selectionColor: Sh.Theme.primary
                                    selectedTextColor: Sh.Theme.primaryForeground
                                }
                            }
                        }
                    }
                    RowLayout {
                        Sh.Button {
                            variant: Sh.Button.Secondary
                            size: Sh.Button.Lg
                            iconName: "rotate-ccw"
                            ToolTip.text: "Restart"
                            ToolTip.visible: hovered
                            onClicked: strokeView.restart()
                        }
                        Sh.Button {
                            variant: Sh.Button.Secondary
                            size: Sh.Button.Lg
                            iconName: "play"
                            ToolTip.text: "Play"
                            ToolTip.visible: hovered
                            onClicked: strokeView.play()
                        }
                        Sh.Button {
                            variant: Sh.Button.Secondary
                            size: Sh.Button.Lg
                            iconName: "pause"
                            ToolTip.text: "Pause"
                            ToolTip.visible: hovered
                            onClicked: strokeView.pause()
                        }
                        Sh.Button {
                            variant: Sh.Button.Secondary
                            size: Sh.Button.Lg
                            iconName: "square"
                            ToolTip.text: "Stop"
                            ToolTip.visible: hovered
                            onClicked: strokeView.stop()
                        }
                        Sh.Button {
                            variant: Sh.Button.Secondary
                            size: Sh.Button.Lg
                            iconName: "skip-back"
                            ToolTip.text: "Previous stroke"
                            ToolTip.visible: hovered
                            onClicked: strokeView.stepBack()
                        }
                        Label {
                            // Stroke counter (KanjiDialog parity):
                            // zero-padded shown count only.
                            text: String(strokeView.shown).padStart(2, "0")
                            font: Qt.font({
                                family: Sh.Theme.fontSans,
                                pointSize: 10 * Sh.Theme.uiScale
                            })
                            color: Sh.Theme.mutedForeground
                        }
                        Sh.Button {
                            variant: Sh.Button.Secondary
                            size: Sh.Button.Lg
                            iconName: "skip-forward"
                            ToolTip.text: "Next stroke"
                            ToolTip.visible: hovered
                            onClicked: strokeView.stepForward()
                        }
                        Label {
                            text: "Speed:"
                            font: Qt.font({
                                family: Sh.Theme.fontSans,
                                pointSize: 10 * Sh.Theme.uiScale
                            })
                            color: Sh.Theme.mutedForeground
                        }
                        Sh.Slider {
                            id: speedSlider
                            objectName: "speedSlider"
                            Layout.preferredWidth: 180 * Sh.Theme.uiScale
                            from: 1
                            to: 10
                            value: 5
                            stepSize: 1
                        }
                    }
                }
            }
            ResultsTable {
                id: wordsModel
                Layout.fillWidth: true
                Layout.fillHeight: true
                model: root.words
                shaper: root.shaper
                queryText: root.kanji ? root.kanji.character : ""
                prefixOn: false
                suffixOn: false
                scopeIndex: root.dict ? root.dict.scopeIndex : 0
                dark: root.dict ? root.dict.darkTheme : true
                colWidths: root.dict ? [root.dict.colWidth0, root.dict.colWidth1] : [140, 140]
                wordMode: true
                onOpenWord: text => {
                    root.wordRequested(text)
                    root.close()
                }
                onOpenKanji: ch => root.openFor(ch)
                onWidthsChanged: (w0, w1) => {
                    root.dict.colWidth0 = w0
                    root.dict.colWidth1 = w1
                    root.dict.save_col_widths()
                }
                onPressed: dialogHover.hideNow()
                onContentMoved: dialogHover.hideNow()
                function refresh() {
                    if (root.kanji && root.kanji.character !== "" && root.dict)
                        root.words.load(root.kanji.character, 50, root.dict.scopeIndex)
                }
            }
        }
        KanjiDialogLists {
            id: dialogLists
            Layout.fillWidth: true
            kanji: root.kanji
            info: root.info
            onKanjiRequested: text => root.openFor(text)
            onHideHoverRequested: dialogHover.hideNow()
            onStripToggled: checked => {
                root.height += checked ? 60 : -60
            }
        }
    }
}
