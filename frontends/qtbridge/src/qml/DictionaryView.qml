// Central dictionary view port (DictionaryWidget.ui):
// toolbar strip (icon buttons + search field + Japanese/meaning
// toggle + scope combo) over a results table with an article
// overlay card and a status line. Mode switch clears the field,
// like the Widgets UI.
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Shadcn as Sh

ColumnLayout {
    id: root
    spacing: 0

    property var dict
    property var shaper
    property var recog
    property var kanji
    property var hover
    property alias resultsTable: resultsTableObj
    property alias articlePane: articlePaneObj
    property alias recogButton: searchRowObj.recogButton
    signal openRecognizer
    signal openKanji(string ch)
    signal openSettings

    // The raw buffer and its debounce live in the Rust UiState.
    property var ui

    // Headless IME self-test (BAKAJITEN_SELFTEST=1 only): drives
    // the real keystroke path and reports "SELFTEST p/f" into the
    // window title (assertable without input injection).
    Timer {
        id: selftestTimer
        interval: 1500
        running: dict.selftest
        repeat: false
        onTriggered: root.runSelftest()
    }
    function runSelftest() {
        let pass = 0
        let fail = 0
        const t = (cond, name) => {
            if (cond) {
                pass++
            } else {
                fail++
                console.log("SELFTEST FAIL: " + name)
            }
        }
        try {
            searchRowObj.searchField.text = ""
            root.ui.search_set("")
            t(searchRowObj.searchField.convertKey("t", 0, 0) === true, "type t handled")
            t(searchRowObj.searchField.convertKey("a", 0, 0) === true, "type a handled")
            t(searchRowObj.searchField.text === "た", "end typing converts")
            t(searchRowObj.searchField.cursorPosition === 1, "cursor follows head")
            t(root.ui.rawInput === "た", "raw syncs verbatim")
            searchRowObj.searchField.text = "ああ"
            searchRowObj.searchField.cursorPosition = 1
            t(searchRowObj.searchField.convertKey("n", 0, 0) === true, "midline n handled")
            t(searchRowObj.searchField.text === "あnあ", "midline n stays raw")
            t(searchRowObj.searchField.cursorPosition === 2, "midline cursor")
            t(searchRowObj.searchField.convertKey("a", 0, 0) === true, "settle handled")
            t(searchRowObj.searchField.text === "あなあ", "vowel settles in place")
            searchRowObj.searchField.text = "s"
            searchRowObj.searchField.cursorPosition = 1
            t(searchRowObj.searchField.convertKey(" ", 0, 0) === true, "space swallowed while pending")
            t(searchRowObj.searchField.text === "s", "pending text untouched")
            searchRowObj.searchField.text = "たべる"
            searchRowObj.searchField.select(0, 3)
            t(searchRowObj.searchField.convertKey("a", 0, 0) === true, "replace handled")
            t(searchRowObj.searchField.text === "あ", "selection replaced")
            t(searchRowObj.searchField.cursorPosition === 1, "replace cursor")
            searchRowObj.searchField.text = "たべる"
            searchRowObj.searchField.select(1, 2)
            t(searchRowObj.searchField.convertKey("k", 0, 0) === true, "mid replace handled")
            t(searchRowObj.searchField.text === "たkる", "mid replacement converts in place")
            t(searchRowObj.searchField.cursorPosition === 2, "mid replace cursor")
            searchRowObj.searchField.text = "n"
            searchRowObj.searchField.cursorPosition = 1
            t(clickBlocker.enabled === true, "clicks blocked while pending")
            searchRowObj.searchField.text = "た"
            searchRowObj.searchField.cursorPosition = 1
            t(clickBlocker.enabled === false, "clicks pass when settled")
            t(recogButton.focusPolicy === Qt.TabFocus, "recog keeps keyboard toggle")
            dict.query = "SENTINEL"
            dict.submit_search("たn")
            t(dict.query === "SENTINEL", "pending never searches")
            dict.submit_search("た")
            t(dict.query === "た", "settled searches converted")
        } catch (e) {
            fail++
            console.log("SELFTEST ERROR: " + e)
        }
        searchRowObj.searchField.text = ""
        root.ui.search_set("")
        console.log("SELFTEST " + pass + "/" + (pass + fail))
    }

    function submitText(text) {
        // Insert at the cursor, replacing any selection (Qt parity);
        // the pick lands verbatim (already converted kana/kanji).
        const field = searchRowObj.searchField
        const s = field.selectionStart
        const e = field.selectionEnd
        const at = s !== e ? s : field.cursorPosition
        const end = s !== e ? e : field.cursorPosition
        field.text = field.text.slice(0, at) + text + field.text.slice(end)
        field.cursorPosition = at + text.length
        root.ui.search_set(field.text)
        field.forceActiveFocus()
        dict.submit_search(field.text)
    }
    // Article meta-link activation: replace the whole search
    // input with the link query (not insert at the cursor).
    function replaceSearch(text) {
        const field = searchRowObj.searchField
        field.text = text
        root.ui.search_set(text)
        field.cursorPosition = text.length
        field.forceActiveFocus()
        dict.submit_search(text)
    }
    // Re-run the current search (also the empty one, which carries
    // the status line) after the dictionary store reloaded.
    function resubmit() {
        dict.submit_search(ui.rawInput)
    }
    function refreshReadings() {
        // Re-run paint shaping after a readings-setting change,
        // and re-render the shown article in the new script.
        if (ui.rawInput !== "")
            dict.submit_search(ui.rawInput)
        if (resultsTable.currentRow >= 0)
            articlePane.showArticle(dict.article_for(resultsTable.currentRow))
    }
    // Window-level kanji hover (KanjiHover parity): every move
    // over this view resolves through the shared controller.
    HoverHandler {
        id: viewHover
        onPointChanged: {
            if (root.hover)
                root.hover.resolve(root.mapToGlobal(point.position.x, point.position.y))
        }
        onHoveredChanged: {
            if (!hovered && root.hover)
                root.hover.leftWindow()
        }
    }

    function recogButtonGlobalPos() {
        return recogButton.mapToGlobal(0, recogButton.height)
    }
    function ink() {
        return Sh.Theme.foreground.toString()
    }

    // Toolbar strip paints the bar surface; the window behind it
    // stays the main surface.
    SearchRow {
        id: searchRowObj
        host: root
        dict: root.dict
        shaper: root.shaper
    }

    // Table + article overlay host: the table always owns the
    // full width; the article card covers its right side (z)
    // while a row is picked instead of shrinking it.
    Item {
        Layout.fillWidth: true
        Layout.fillHeight: true
        // Content margins (Breeze central-widget parity): the
        // table/pane sit inset from the window edges and the
        // toolbar above.
        Layout.leftMargin: Sh.Theme.space2
        Layout.rightMargin: Sh.Theme.space2
        Layout.topMargin: Sh.Theme.space2
        Layout.bottomMargin: Sh.Theme.space2 / 2

        SplitView {
            anchors.fill: parent

            ResultsTable {
                id: resultsTableObj
                ui: root.ui
                objectName: "resultsTable"
                SplitView.preferredWidth: parent.width
                SplitView.fillHeight: true
                Layout.fillWidth: true
                Layout.fillHeight: true
                model: root.dict
                shaper: root.shaper
                queryText: root.dict ? root.dict.query : ""
                prefixOn: root.dict ? root.dict.prefixOn : true
                suffixOn: root.dict ? root.dict.suffixOn : false
                scopeIndex: root.dict ? root.dict.scopeIndex : 0
                dark: root.dict ? root.dict.darkTheme : true
                colWidths: root.dict ? [root.dict.colWidth0, root.dict.colWidth1] : [140, 140]
                onRowSelected: row => articlePane.showArticle(dict.article_for(row))
                onContentMoved: if (root.hover)
                    root.hover.hideNow()
                onPressed: if (root.hover)
                    root.hover.hideNow()
                onOpenKanji: ch => root.openKanji(ch)
                onWidthsChanged: (w0, w1) => {
                    dict.colWidth0 = w0
                    dict.colWidth1 = w1
                    dict.save_col_widths()
                }
            }
        }

        // Article card overlay (RecognizerPanel parity: shadow,
        // border and padding live in the pane itself): covers the
        // right 40% of the table while a row is picked; the card
        // slides in/out inside it (see ArticlePane).
        ArticlePane {
            id: articlePaneObj
            objectName: "articlePane"
            anchors.right: parent.right
            anchors.top: parent.top
            anchors.bottom: parent.bottom
            width: parent.width * 0.4
            z: 10
            visible: hasArticle
            shaper: root.shaper
            kanji: root.kanji
            onOpenKanji: ch => root.openKanji(ch)
            onLinkRequested: text => root.replaceSearch(text)
            onContentMoved: if (root.hover)
                root.hover.hideNow()
            // Close unselects the row: selection highlight and
            // the shown article clear together.
            onCloseRequested: {
                ui.select_row(-1)
                articlePane.clearArticle()
            }
        }
    }

    // Status line (statusbar parity): 1px top border over
    // padded status text.
    Rectangle {
        Layout.fillWidth: true
        Layout.preferredHeight: 1
        color: Sh.Theme.border
    }
    Label {
        Layout.fillWidth: true
        Layout.leftMargin: Sh.Theme.space2
        Layout.rightMargin: Sh.Theme.space2
        Layout.topMargin: 4
        Layout.bottomMargin: 4
        font: Qt.font({
            family: Sh.Theme.fontSans,
            pointSize: 10 * Sh.Theme.uiScale
        })
        color: Sh.Theme.mutedForeground
        elide: Text.ElideRight
        text: root.dict ? root.dict.statusText : "Loading dictionaries…"
    }
}
