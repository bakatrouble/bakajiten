// Modeless kanji dialog port (KanjiDialog.ui): Info tab with the
// stroke-order diagram + detail rows + playback controls, Words
// tab, Parts / Part of strips.
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Window {
    id: root
    // KanjiDialog::setCharacter title (stroke count + radical).
    title: info ? ("Kanji information - Stroke count: " + info.strokes + " Radical: " + (info.radical > 0 ? (info.radical + " (" + info.radicalGlyph + ")") : "-")) : "Kanji"
    width: 800
    height: 570
    minimumWidth: 800
    minimumHeight: 500
    color: bgColor
    // Global widget theme at the window level: controls that
    // read the palette (slider groove, checkbox text, tab
    // defaults) inherit the app theme instead of the system
    // Fusion palette.
    palette.window: theme ? theme.backgroundPrimary : palette.window
    palette.windowText: theme ? theme.fontPrimaryColor : palette.windowText
    palette.button: theme ? theme.buttonColor : palette.button
    palette.buttonText: theme ? theme.fontPrimaryColor : palette.buttonText
    palette.text: theme ? theme.fontPrimaryColor : palette.text
    palette.base: theme ? theme.backgroundPrimary : palette.base
    palette.highlight: theme ? theme.accentColor : palette.highlight
    palette.highlightedText: theme ? theme.whiteColor : palette.highlightedText

    property var kanji
    property var dict
    property var recog
    property var words
    property var shaper
    property var theme
    property color bgColor: "white"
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
        theme: root.theme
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
        var target = kanji.first_kanji(ch)
        if (target === "" || !kanji.is_kanji(target))
            return
        kanji.open(ch)
        info = kanji.info
        // Parts enable rule (KanjiDialog parity): only when the
        // character decomposes into other parts.
        var decomposable = info !== null && info.parts.length > 0 && !(info.parts.length === 1 && info.parts[0] === info.character)
        dialogLists.partsCheck.enabled = decomposable
        if (!decomposable)
            dialogLists.partsCheck.checked = false
        dialogLists.partOfModel.refresh()
        if (kanji.character !== "")
            words.load(kanji.character, 50, dict ? dict.scopeIndex : 0)
        visible = true
        raise()
    }

    // Info block (KanjiDialog parity): one rich-text block,
    // caption run (dim, bold) plus value run per detail row;
    // rows compiled in Rust (kanji_details), captions mapped
    // here by key like the C++ switch.
    function captionFor(key) {
        switch (key) {
        case "Meaning": return "Meanings:"
        case "On": return "ON readings:"
        case "Kun": return "Kun readings:"
        case "Nanori": return "Nanori:"
        case "Chinese": return "Chinese:"
        case "Korean": return "Korean:"
        case "Vietnamese": return "Vietnamese:"
        case "Strokes": return "Strokes:"
        case "Grade": return "Grade:"
        case "Jlpt": return "JLPT:"
        case "Frequency": return "Frequency:"
        case "Radical": return "Radical:"
        case "RadicalNames": return "Radical names:"
        case "Unicode": return "Unicode:"
        case "Jis0208": return "JIS X0208:"
        case "Jis0212": return "JIS X0212:"
        case "Jis0213": return "JIS X0213:"
        case "Jis0208Refs": return "JIS X0208 refs:"
        case "Skip": return "SKIP:"
        case "FourCorner": return "Four corner:"
        case "Deroo": return "De Roo:"
        case "ShDesc": return "SH:"
        case "Nelson": return "Nelson:"
        case "Njecd": return "NJECD:"
        case "Oneill": return "O'Neill:"
        case "DerooVariant": return "De Roo refs:"
        case "ShRefs": return "SH refs:"
        default: return key + ":"
        }
    }
    function escHtml(s) {
        return String(s || "").replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;")
    }
    function buildInfoHtml() {
        if (root.info === null || root.info.details === undefined)
            return ""
        var dim = theme ? theme.fontDimmedColor.toString() : "#808080"
        var body = theme ? theme.fontPrimaryColor.toString() : "#000000"
        var out = ""
        for (var i = 0; i < root.info.details.length; i++) {
            var d = root.info.details[i]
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
        TabBar {
            id: tabs
            Layout.fillWidth: true
            // Global widget theme: explicit faces/text (the
            // Fusion defaults would leak the system palette).
            background: Rectangle {
                color: theme ? theme.backgroundSecondary : "transparent"
            }
            TabButton {
                text: "Info"
                background: Rectangle {
                    color: parent.checked ? (theme ? theme.backgroundPrimary : "transparent") : (theme ? theme.backgroundSecondary : "transparent")
                    border.width: theme ? theme.borderWidth : 1
                    border.color: theme ? theme.strokeColor : "transparent"
                }
                contentItem: Text {
                    text: parent.text
                    font: theme ? theme.bodyFont : undefined
                    color: theme ? (parent.checked ? theme.accentColor : theme.fontPrimaryColor) : undefined
                    horizontalAlignment: Text.AlignHCenter
                    verticalAlignment: Text.AlignVCenter
                }
            }
            TabButton {
                text: "Words"
                background: Rectangle {
                    color: parent.checked ? (theme ? theme.backgroundPrimary : "transparent") : (theme ? theme.backgroundSecondary : "transparent")
                    border.width: theme ? theme.borderWidth : 1
                    border.color: theme ? theme.strokeColor : "transparent"
                }
                contentItem: Text {
                    text: parent.text
                    font: theme ? theme.bodyFont : undefined
                    color: theme ? (parent.checked ? theme.accentColor : theme.fontPrimaryColor) : undefined
                    horizontalAlignment: Text.AlignHCenter
                    verticalAlignment: Text.AlignVCenter
                }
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
                            Layout.preferredWidth: 320
                            Layout.preferredHeight: 320
                            theme: root.theme
                            strokes: kanji.strokes
                            speed: speedSlider.value
                        }
                        Flickable {
                            Layout.fillWidth: true
                            Layout.fillHeight: true
                            // Without a preferred width the flickable
                            // collapses to zero in the row (the stroke
                            // view's preferred width wins everything).
                            Layout.preferredWidth: 280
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
                                    font: theme ? theme.bodyFont : undefined
                                    color: theme ? theme.fontPrimaryColor : undefined
                                    selectionColor: theme ? theme.accentColor : undefined
                                    selectedTextColor: theme ? theme.whiteColor : undefined
                                }
                            }
                        }
                    }
                    RowLayout {
                        MButton { theme: root.theme; text: "Restart"; minWidth: 0; buttonHeight: 32; onClicked: strokeView.restart() }
                        MButton { theme: root.theme; text: "Play"; minWidth: 0; buttonHeight: 32; onClicked: strokeView.play() }
                        MButton { theme: root.theme; text: "Pause"; minWidth: 0; buttonHeight: 32; onClicked: strokeView.pause() }
                        MButton { theme: root.theme; text: "Stop"; minWidth: 0; buttonHeight: 32; onClicked: strokeView.stop() }
                        MButton { theme: root.theme; text: "Previous stroke"; minWidth: 0; buttonHeight: 32; onClicked: strokeView.stepBack() }
                        Label {
                            // Stroke counter (KanjiDialog parity):
                            // zero-padded shown count only.
                            text: String(strokeView.shown).padStart(2, "0")
                            font: theme ? theme.bodyFont : undefined
                            color: theme ? theme.fontSecondaryColor : undefined
                        }
                        MButton { theme: root.theme; text: "Next stroke"; minWidth: 0; buttonHeight: 32; onClicked: strokeView.stepForward() }
                        Label {
                            text: "Speed:"
                            font: theme ? theme.bodyFont : undefined
                            color: theme ? theme.fontSecondaryColor : undefined
                        }
                        // Themed groove/handle (Fusion paints the
                        // groove from the system palette otherwise).
                        Slider {
                            id: speedSlider
                            objectName: "speedSlider"
                            from: 1
                            to: 10
                            value: 5
                            background: Item {
                                implicitWidth: 180
                                implicitHeight: 16
                                // Groove rects keep an explicit 4px
                                // height (the control otherwise
                                // stretches the background to the
                                // full slider height).
                                Rectangle {
                                    anchors.centerIn: parent
                                    width: parent.width
                                    height: 4
                                    radius: 2
                                    color: theme ? theme.strokeColor : "transparent"
                                    Rectangle {
                                        width: speedSlider.visualPosition * parent.width
                                        height: parent.height
                                        radius: 2
                                        color: theme ? theme.accentColor : "transparent"
                                    }
                                }
                            }
                            handle: Rectangle {
                                implicitWidth: 16
                                implicitHeight: 16
                                radius: 8
                                color: theme ? theme.buttonColor : "transparent"
                                border.width: theme ? theme.borderWidth : 1
                                border.color: theme ? theme.strokeColor : "transparent"
                                x: parent.leftPadding + parent.visualPosition * parent.availableWidth - width / 2
                                y: (parent.height - height) / 2
                            }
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
                theme: root.theme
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
                onWidthsChanged: (w0, w1) => { root.dict.colWidth0 = w0; root.dict.colWidth1 = w1; root.dict.save_col_widths() }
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
            theme: root.theme
            onKanjiRequested: text => root.openFor(text)
            onHideHoverRequested: dialogHover.hideNow()
            onStripToggled: checked => { root.height += checked ? 70 : -70 }
        }
    }
}
