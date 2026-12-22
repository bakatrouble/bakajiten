// Main window: QMainWindow shell port (MainWindow.ui).
// Central widget is DictionaryView; File menu holds Settings,
// Dictionaries and Quit (Widgets parity); theme + scale apply live.
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtTest
import bakajiten_qtbridge

ApplicationWindow {
    id: root
    width: 1100
    height: 750
    visible: true
    title: "bakajiten"
    color: theme.backgroundPrimary
    onActiveChanged: {
        if (!active)
            mainHover.hideNow()
    }

    // Set from Rust at startup (debug/test sidecar path; empty in
    // release, where the font ships inside the QML bundle).
    property string cjkFontUrl: ""

    // Offscreen probe harness (tests/qml_probe.rs): when the
    // test binary hands a recorder QObject in as the "probe"
    // initial object, a phase timer drives the live scene with
    // QtTest synthesis and records observations back into it.
    // Null in production (timer idle, no test code runs).
    property var probe: null

    function findByName(item, name) {
        if (!item)
            return null
        if (item.objectName === name)
            return item
        const kids = item.children || (item.contentItem ? [item.contentItem] : [])
        for (let i = 0; i < kids.length; i++) {
            const found = findByName(kids[i], name)
            if (found)
                return found
        }
        return null
    }
    function findCell(table, rowWanted, colWanted) {
        const content = table.contentItem
        if (!content)
            return null
        for (let i = 0; i < content.children.length; i++) {
            const c = content.children[i]
            if (c.row === rowWanted && c.column === colWanted)
                return c
        }
        return null
    }
    TestCase {
        id: probeTester
        name: "probe"
        // Synthesis only: never auto-run a test suite (it would
        // quit the app before the probe timer phases run).
        when: false
    }
    Timer {
        id: probeTimer
        interval: 120
        running: root.probe !== null
        repeat: true
        property int phase: 0
        onTriggered: {
            phase++
            root.probe.mark_phase(phase)
            try {
                root.runProbePhase(phase)
            } catch (e) {
                root.probe.note("error", String(e))
                Qt.quit()
            }
            if (phase >= 40)
                Qt.quit()
        }
    }
    function runProbePhase(phase) {
        const sf = findByName(root.contentItem, "searchField")
        const table = findByName(root.contentItem, "resultsTable")
        const pane = findByName(root.contentItem, "articlePane")
        if (phase === 1) {
            sf.forceActiveFocus()
            probeTester.keyClick(Qt.Key_T)
            probeTester.keyClick(Qt.Key_E)
        } else if (phase === 4) {
            const view = findByName(table, "resultsTableView")
            probe.note("rows", String(view ? view.rows : -1))
        } else if (phase === 5) {
            const cell = findCell(findByName(table, "resultsTableView"), 9, 0)
            if (cell)
                probeTester.mouseClick(cell, 20, Math.round(cell.height / 2))
        } else if (phase === 8) {
            probe.note("heading", pane.article ? pane.article.heading : "")
            probe.note("hasArticle", String(pane.hasArticle))
        } else if (phase === 9) {
            const hw = findByName(pane, "headingWrap")
            if (hw)
                probeTester.mousePress(hw, 25, 30, Qt.LeftButton)
        } else if (phase === 10) {
            const hw = findByName(pane, "headingWrap")
            if (hw)
                probeTester.mouseMove(hw, 70, 45, Qt.LeftButton)
        } else if (phase === 11) {
            const hw = findByName(pane, "headingWrap")
            const bin = findByName(pane, "copyBin")
            if (hw)
                probeTester.mouseRelease(hw, 90, 55, Qt.LeftButton)
            probe.note("selection", bin ? bin.selectedText : "")
        } else if (phase === 12) {
            // The article overlay covers the table: dismiss it
            // (200 ms exit slide) before clicking the cell, or the
            // clicks land on the overlay guard.
            pane.closeRequested()
        } else if (phase === 15) {
            const cell = findCell(findByName(table, "resultsTableView"), 9, 0)
            if (cell) {
                const cy = Math.round(cell.height / 2)
                probeTester.mouseDoubleClickSequence(cell, 8, cy)
            }
        } else if (phase === 18) {
            const dlg = kanjiDialog
            probe.note("dialogVisible", String(dlg && dlg.visible))
            probe.note("dialogChar", dlg && dlg.info ? dlg.info.character : "")
            if (dlg)
                dlg.visible = false
        } else if (phase === 19) {
            const dd = dictsDialog
            if (dd)
                dd.openDialog()
        } else if (phase === 21) {
            const dd = dictsDialog
            probe.note("dictVisible", String(dd && dd.visible))
            if (dd)
                dd.visible = false
            Qt.quit()
        }
    }

    Theme {
        id: theme
        fontUrl: root.cjkFontUrl
    }

    DictionaryBackend { id: dictBackend }
    // Palette probe: ApplicationWindow itself exposes no palette.
    Control { id: paletteProbe; visible: false }    RecognizerBackend { id: recogBackend }
    SettingsBackend { id: settingsBackend }
    DataBackend { id: dataBackend }
    KanjiBackend { id: kanjiBackend }
    ShapeBackend { id: shapeBackend }
    WordsBackend { id: wordsBackend }

    menuBar: MenuBar {
        // Scaled with the interface: native menus ignore the UI
        // scale unless their font tracks it (body grows with
        // fontScale, so the bar grows too). Titles and popups use
        // explicit delegates (never palette roles: those once ate
        // the menu titles entirely); ink follows the app theme.
        font: theme.bodyFont
        delegate: MenuBarItem {
            id: barItem
            // Native QMenuBar item padding (Widgets parity): the
            // style defaults are tighter than QStyle's menu
            // metrics (~12px sides, ~10px top/bottom at 100%).
            leftPadding: 12
            rightPadding: 12
            topPadding: 10
            bottomPadding: 10
            contentItem: Text {
                text: barItem.text.replace("&", "")
                font: theme.bodyFont
                color: theme.fontPrimaryColor
                verticalAlignment: Text.AlignVCenter
            }
            background: Rectangle {
                color: barItem.highlighted ? theme.buttonHoverColor : "transparent"
            }
        }
        background: Rectangle {
            color: theme.backgroundSecondary
            // 1px bottom edge (Breeze menubar parity): the bar
            // shares its fill with the toolbar strip below.
            Rectangle {
                anchors.bottom: parent.bottom
                width: parent.width
                height: 1
                color: theme.strokeColor
            }
        }
        Menu {
            title: "&File"
            font: theme.bodyFont
            background: Rectangle {
                color: theme.popupColor
                border.width: theme.borderWidth
                border.color: theme.strokeColor
            }
            delegate: MenuItem {
                id: fileItem
                contentItem: RowLayout {
                    Label {
                        text: fileItem.text.replace("&", "")
                        font: theme.bodyFont
                        color: fileItem.highlighted ? theme.whiteColor : theme.fontPrimaryColor
                        Layout.fillWidth: true
                    }
                    Label {
                        text: fileItem.action?.shortcut ? String(fileItem.action.shortcut) : ""
                        font: theme.bodyFont
                        color: fileItem.highlighted ? theme.whiteColor : theme.fontSecondaryColor
                    }
                }
                background: Rectangle {
                    color: fileItem.highlighted ? theme.accentColor : "transparent"
                }
            }
            Action {
                text: "Settings…"
                onTriggered: settingsDialog.openDialog()
            }
            Action {
                text: "&Dictionaries…"
                onTriggered: dictsDialog.openDialog()
            }
            Action {
                text: "&Quit"
                shortcut: "Ctrl+Q"
                onTriggered: Qt.quit()
            }
        }
        Menu {
            title: "&Help"
            font: theme.bodyFont
            background: Rectangle {
                color: theme.popupColor
                border.width: theme.borderWidth
                border.color: theme.strokeColor
            }
            delegate: MenuItem {
                id: helpItem
                contentItem: RowLayout {
                    Label {
                        text: helpItem.text.replace("&", "")
                        font: theme.bodyFont
                        color: helpItem.highlighted ? theme.whiteColor : theme.fontPrimaryColor
                        Layout.fillWidth: true
                    }
                    Label {
                        text: helpItem.action?.shortcut ? String(helpItem.action.shortcut) : ""
                        font: theme.bodyFont
                        color: helpItem.highlighted ? theme.whiteColor : theme.fontSecondaryColor
                    }
                }
                background: Rectangle {
                    color: helpItem.highlighted ? theme.accentColor : "transparent"
                }
            }
            Action {
                text: "&About"
                onTriggered: aboutDialog.open()
            }
            Action {
                text: "About &Qt"
                onTriggered: aboutQtDialog.open()
            }
        }
    }

    // Window-level kanji hover (KanjiHover parity): one shared
    // card for the table, article and recognizer strip. Order is
    // front-to-back stacking: the article overlay covers the
    // table, so it resolves (and blocks) before it.
    KanjiHover {
        id: mainHover
        card: hoverCard
        surfaces: [recogPanel.strip, dictView.articlePane, dictView.resultsTable]
    }
    KanjiHoverCard {
        id: hoverCard
        cardBackend: kanjiBackend
        theme: theme
    }

    DictionaryView {
        id: dictView
        anchors.fill: parent
        hover: mainHover
        dict: dictBackend
        shaper: shapeBackend
        recog: recogBackend
        kanji: kanjiBackend
        theme: theme
        onOpenRecognizer: recogPanel.toggleUnder(recogButtonGlobalPos())
        onOpenKanji: kanjiDialog.openFor(ch)
        onOpenSettings: settingsDialog.openDialog()
    }

    RecognizerPanel {
        id: recogPanel
        hover: mainHover
        backend: recogBackend
        dict: dictBackend
        shaper: shapeBackend
        theme: theme
        onAccepted: text => dictView.submitText(text)
    }
    // Pen-button active state follows the panel (it toggles on pen
    // click, hides on its close button): assignment, never
    // a binding, so the checkable button keeps working.
    Connections {
        target: recogPanel
        function onVisibleChanged() { dictView.recogButton.checked = recogPanel.visible }
    }
    // Table-click dismiss: pressing a results cell closes the
    // recognizer panel (via the table's own pressed signal, so
    // wheel scrolling and text selection are unaffected). Every
    // other widget (search field, buttons, article) leaves the
    // panel open; it also closes via the pen toggle or its own
    // close button.
    Connections {
        target: dictView.resultsTable
        function onPressed() { recogPanel.visible = false }
    }


    SettingsDialog {
        id: settingsDialog
        backend: settingsBackend
        theme: theme
        onAcceptedSettings: {
            theme.fontScale = settingsBackend.appliedScale
            root.applyThemeMode(settingsBackend.theme)
            dictView.refreshReadings()
        }
    }
    DictionariesDialog {
        id: dictsDialog
        objectName: "dictionariesDialog"
        backend: dataBackend
        theme: theme
    }
    KanjiDialog {
        id: kanjiDialog
        objectName: "kanjiDialog"
        kanji: kanjiBackend
        dict: dictBackend
        recog: recogBackend
        words: wordsBackend
        shaper: shapeBackend
        theme: theme
        bgColor: theme.backgroundPrimary
        onWordRequested: text => dictView.submitText(text)
    }

    Dialog {
        id: aboutDialog
        title: "About bakajiten"
        standardButtons: Dialog.Ok
        Label { text: "bakajiten — Japanese dictionary (Qt Quick port)." }
    }
    Dialog {
        id: aboutQtDialog
        title: "About Qt"
        standardButtons: Dialog.Ok
        Label { text: "Built with Qt Quick and Rust." }
    }

    // System palette probe, taken once at startup (the OS theme
    // does not change under a running session): "system" theme
    // mode follows this, "light"/"dark" override it.
    property bool systemDark: true
    function applyThemeMode(mode) {
        var dark = mode === "dark" ? true : mode === "light" ? false : root.systemDark
        theme.dark = dark
        dictBackend.darkTheme = dark
    }

    Component.onCompleted: {
        settingsBackend.reload()
        theme.fontScale = settingsBackend.appliedScale > 0 ? settingsBackend.appliedScale : 1.0
        dictBackend.submit_search("")
        var w = paletteProbe.palette.window
        root.systemDark = (0.299 * w.r + 0.587 * w.g + 0.114 * w.b) < 0.5
        root.applyThemeMode(settingsBackend.theme)
        dataBackend.refresh()
        // Missing required artifacts open Dictionaries on startup —
        // nothing downloads without a click.
        if (dataBackend.missing_required().length > 0)
            dictsDialog.openDialog()
    }
}
