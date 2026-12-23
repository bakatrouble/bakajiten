// Offscreen probe driver (tests/qml_probe.rs): instantiated
// only by ProbeMain.qml (test-only wrapper around Main). When
// the test binary hands a recorder QObject in as the "probe"
// initial object, this timer drives the live scene with QtTest
// synthesis (item-local events, no OS cursor) and records
// observations back. Production Main.qml never loads this.
import QtQuick
import QtTest
import Shadcn as Sh

Item {
    id: driver
    visible: false

    property var probe: null
    property var target: null
    property var kanjiDialog: null
    property var dictsDialog: null
    property var settingsDialog: null
    property var aboutDialog: null
    property var aboutQtDialog: null
    property var hoverCard: null
    property var fileMenu: null

    function findByName(item, name) {
        if (!item)
            return null
        if (item.objectName === name)
            return item
        const kids = [...(item.children || []), ...(item.contentItem ? [item.contentItem] : []), ...(item.header ? [item.header] : []), ...(item.footer ? [item.footer] : []), ...(item.background ? [item.background] : [])]
        for (let i = 0; i < kids.length; i++) {
            const found = findByName(kids[i], name)
            if (found)
                return found
        }
        return null
    }
    function findByText(item, text) {
        if (!item)
            return null
        if (item.text === text)
            return item
        const kids = [...(item.children || []), ...(item.contentItem ? [item.contentItem] : [])]
        for (let i = 0; i < kids.length; i++) {
            const found = findByText(kids[i], text)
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
        running: driver.probe !== null
        repeat: true
        property int phase: 0
        onTriggered: {
            phase++
            driver.probe.mark_phase(phase)
            try {
                driver.runProbePhase(phase)
            } catch (e) {
                driver.probe.note("error", String(e))
                Qt.quit()
            }
            if (phase >= 40) {
                // Qt.quit() alone is swallowed in the offscreen
                // probe (nested menu loop); close every window
                // so quitOnLastWindowClosed fires, then quit.
                if (driver.fileMenu)
                    driver.fileMenu.close()
                if (driver.dictsDialog)
                    driver.dictsDialog.close()
                if (driver.settingsDialog)
                    driver.settingsDialog.close()
                if (driver.aboutDialog)
                    driver.aboutDialog.close()
                if (driver.aboutQtDialog)
                    driver.aboutQtDialog.close()
                if (driver.kanjiDialog)
                    driver.kanjiDialog.close()
                if (driver.hoverCard)
                    driver.hoverCard.close()
                driver.target.close()
                Qt.quit()
            }
        }
    }
    function runProbePhase(phase) {
        const sf = findByName(driver.target.contentItem, "searchField")
        const table = findByName(driver.target.contentItem, "resultsTable")
        const pane = findByName(driver.target.contentItem, "articlePane")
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
        } else if (phase === 14) {
            const cell = findCell(findByName(table, "resultsTableView"), 9, 0)
            if (cell)
                probeTester.mouseMove(cell, 8, Math.round(cell.height / 2), 0, Qt.NoButton)
        } else if (phase === 17) {
            probe.note("hoverChar", driver.hoverCard.info ? driver.hoverCard.info.character : "")
            probe.note("hoverVisible", String(driver.hoverCard.visible))
            const hc = driver.hoverCard.children.length > 0 ? driver.hoverCard.children[0] : null
            probe.note("hoverOpened", hc ? String(hc.opened) : "nochild")
            driver.hoverCard.close()
        } else if (phase === 18) {
            const cell = findCell(findByName(table, "resultsTableView"), 9, 0)
            if (cell) {
                const cy = Math.round(cell.height / 2)
                probeTester.mouseDoubleClickSequence(cell, 8, cy)
            }
        } else if (phase === 20) {
            const dlg = driver.kanjiDialog
            probe.note("dialogVisible", String(dlg && dlg.visible))
            probe.note("dialogChar", dlg && dlg.info ? dlg.info.character : "")
            const strip = findByName(dlg, "partOfStrip")
            const d0 = strip ? strip.itemAtIndex(0) : null
            probe.note("partOfCount", String(strip ? strip.count : -1))
            probe.note("partOfFirst", d0 ? d0.cellText : "nodelegate")
        } else if (phase === 21) {
            const dlg = driver.kanjiDialog
            const strip = findByName(dlg, "partOfStrip")
            const d0 = strip ? strip.itemAtIndex(0) : null
            if (d0) {
                probe.note("partOfW", String(strip.width))
                probeTester.mouseWheel(d0, Math.round(d0.width / 2), Math.round(d0.height / 2), 0, -240)
                probe.note("partOfScrollX", String(strip.contentX))
            }
            if (dlg)
                dlg.visible = false
            const dd = driver.dictsDialog
            if (dd)
                dd.openDialog()
        } else if (phase === 24) {
            const view = findByName(table, "resultsTableView")
            const hw = findByName(pane, "headingWrap")
            probe.note("tableY0", String(view ? view.contentY : -1))
            if (hw) {
                probeTester.mouseWheel(hw, 30, 20, 0, -240)
                probeTester.mouseWheel(hw, 30, 20, 0, -240)
            }
            // Wheel over the pane itself (card margins / empty
            // areas the flickable does not cover).
            probeTester.mouseWheel(pane, 60, Math.round(pane.height * 0.9), 0, -240)
        } else if (phase === 25) {
            const rb = findByName(driver.target, "recogButton")
            if (rb)
                probeTester.mouseClick(rb, Math.round(rb.width / 2), Math.round(rb.height / 2))
        } else if (phase === 26) {
            const panel = findByName(driver.target, "recognizerPanel")
            probe.note("recogVisible", String(panel && panel.visible))
            const cv = findByName(driver.target, "handwritingCanvas")
            if (cv) {
                probeTester.mouseWheel(cv, Math.round(cv.width / 2), Math.round(cv.height / 2), 0, -240)
                probeTester.mouseWheel(cv, Math.round(cv.width / 2), Math.round(cv.height / 2), 0, -240)
            }
            const view2 = findByName(table, "resultsTableView")
            probe.note("tableY2", String(view2 ? view2.contentY : -1))
            const hcell = findCell(view2, 9, 0)
            if (hcell)
                probeTester.mouseMove(hcell, 20, Math.round(hcell.height / 2), 0, Qt.NoButton)
            probe.note("hoverRow", String(table.hoverRow))
        } else if (phase === 27) {
            probe.note("menuImplicitW", String(Math.round(driver.fileMenu.implicitWidth)))
            probe.note("menuImplicitH", String(Math.round(driver.fileMenu.implicitHeight)))
            driver.fileMenu.open()
        } else if (phase === 28) {
            probe.note("menuOpened", String(driver.fileMenu.visible && driver.fileMenu.width > 0 && driver.fileMenu.height > 0))
            driver.fileMenu.close()
            const view = findByName(table, "resultsTableView")
            probe.note("tableY1", String(view ? view.contentY : -1))
        } else if (phase === 29) {
            const dd = driver.dictsDialog
            if (dd) {
                dd.openDialog()
                probe.note("dictReopenWidth", String(Math.round(dd.width)))
                probe.note("dictReopenFloor", String(Math.round(dd.contentMinWidth)))
            }
        } else if (phase === 30) {
            const dd = driver.dictsDialog
            probe.note("dictWidthAfterOpen", String(Math.round(dd ? dd.width : -1)))
            const closeBtn = dd ? findByName(dd, "dictCloseBtn") : null
            probe.note("dictCloseFound", String(!!closeBtn))
            if (closeBtn)
                probeTester.mouseClick(closeBtn, Math.round(closeBtn.width / 2), Math.round(closeBtn.height / 2))
            probe.note("dictClosedAfterClick", String(dd && dd.visible))
        } else if (phase === 31) {
            const dd = driver.dictsDialog
            probe.note("dictStillClosed", String(dd && dd.visible))
            probe.note("dictWidthLater", String(Math.round(dd ? dd.width : -1)))
        } else if (phase === 23) {
            const dd = driver.dictsDialog
            probe.note("dictVisible", String(dd && dd.visible))
            probe.note("dictModal", String(dd && dd.modal))
            probe.note("settingsModal", String(driver.settingsDialog && driver.settingsDialog.modal))
            probe.note("aboutModal", String(driver.aboutDialog && driver.aboutDialog.modal))
            probe.note("dictWindow", String(dd && dd.popupType))
            probe.note("settingsWindow", String(driver.settingsDialog && driver.settingsDialog.popupType))
            probe.note("aboutWindow", String(driver.aboutDialog && driver.aboutDialog.popupType))
            probe.note("dictHeader", String(dd && dd.showHeader))
            probe.note("settingsHeader", String(driver.settingsDialog && driver.settingsDialog.showHeader))
            probe.note("aboutHeader", String(driver.aboutDialog && driver.aboutDialog.showHeader))
            probe.note("aboutQtHeader", String(driver.aboutQtDialog && driver.aboutQtDialog.showHeader))
            probe.note("kanjiHeader", String(driver.kanjiDialog && driver.kanjiDialog.showHeader))
            probe.note("kanjiWindow", String(driver.kanjiDialog && driver.kanjiDialog.popupType))
            probe.note("overlayBlur", String(Sh.Theme.overlayBlur))
            if (dd) {
                dd.width = 10
                probe.note("dictMinClamp", String(Math.round(dd.width)))
                probe.note("dictMinFloor", String(Math.round(dd.contentMinWidth)))
            }
            const sd = driver.settingsDialog
            if (sd) {
                sd.openDialog()
                sd.width = 10
                probe.note("settingsMinClamp", String(Math.round(sd.width)))
                probe.note("settingsMinFloor", String(Math.round(sd.contentMinWidth)))
                sd.visible = false
            }
            if (dd)
                dd.visible = false
        }
    }
}
