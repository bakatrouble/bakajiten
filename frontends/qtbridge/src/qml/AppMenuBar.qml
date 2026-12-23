// Native platform menu bar (File/Help): kept as Controls
// MenuBar for native menu integration; items styled with
// shadcn metrics (see Main.qml history). Actions emit signals
// the window connects to its dialogs.
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Shadcn as Sh

MenuBar {
    id: root

    signal settingsRequested
    signal dictionariesRequested
    signal aboutRequested
    signal aboutQtRequested
    signal checkUpdatesRequested
    signal testReplacementRequested

    // Artifact builds only (C++ parity): unset builds hide the
    // manual update check instead of a dead menu item.
    property bool updateChecksEnabled: false

    property alias fileMenu: fileMenu
    readonly property font bodyFont: Qt.font({
        family: Sh.Theme.fontSans,
        pointSize: 10 * Sh.Theme.uiScale
    })
    // Scaled with the interface: native menus ignore the UI
    // scale unless their font tracks it (body grows with
    // fontScale, so the bar grows too). Titles and popups use
    // explicit delegates (never palette roles: those once ate
    // the menu titles entirely); ink follows the app theme.
    font: bodyFont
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
            font: bodyFont
            color: (barItem.highlighted || barItem.hovered) ? Sh.Theme.primaryForeground : Sh.Theme.foreground
            verticalAlignment: Text.AlignVCenter
        }
        background: Rectangle {
            radius: Sh.Theme.radiusSm
            color: (barItem.highlighted || barItem.hovered) ? Sh.Theme.primary : "transparent"
        }
    }
    background: Rectangle {
        color: Sh.Theme.secondary
        // 1px bottom edge (Breeze menubar parity): the bar
        // shares its fill with the toolbar strip below.
        Rectangle {
            anchors.bottom: parent.bottom
            width: parent.width
            height: 1
            color: Sh.Theme.border
        }
    }
    Menu {
        id: fileMenu
        title: "&File"
        font: bodyFont
        padding: Sh.Theme.space1
        background: Rectangle {
            implicitWidth: 200
            implicitHeight: 40
            color: Sh.Theme.popover
            radius: Sh.Theme.radiusLg
            border.width: 1
            border.color: Sh.Theme.border
        }
        // Highlight-free list: the style's ListView highlight
        // (blue) showed through our translucent item wash.
        contentItem: ListView {
            implicitHeight: contentHeight
            implicitWidth: { // widest delegate (list alone reports 0)
                let w = 0
                for (let i = 0; i < count; i++) {
                    const it = itemAtIndex(i)
                    if (it && it.implicitWidth > w)
                        w = it.implicitWidth
                }
                return w
            }
            model: fileMenu.contentModel
            interactive: Window.window ? contentHeight + fileMenu.topPadding + fileMenu.bottomPadding > fileMenu.height : false
            clip: true
            currentIndex: fileMenu.currentIndex
            ScrollIndicator.vertical: ScrollIndicator {}
        }
        delegate: MenuItem {
            id: fileItem
            implicitHeight: 28 * Sh.Theme.uiScale
            leftPadding: Sh.Theme.space2
            rightPadding: Sh.Theme.space2
            topPadding: 0
            bottomPadding: 0
            contentItem: RowLayout {
                spacing: Sh.Theme.space2
                Label {
                    text: fileItem.text.replace("&", "")
                    font: Qt.font({
                        family: Sh.Theme.fontSans,
                        pixelSize: Sh.Theme.textXs
                    })
                    color: (fileItem.highlighted || fileItem.hovered) ? Sh.Theme.primaryForeground : Sh.Theme.foreground
                    Layout.fillWidth: true
                }
                Label {
                    text: fileItem.action?.shortcut ? String(fileItem.action.shortcut) : ""
                    font: Qt.font({
                        family: Sh.Theme.fontSans,
                        pixelSize: 10 * Sh.Theme.uiScale,
                        letterSpacing: 1 * Sh.Theme.uiScale
                    })
                    color: (fileItem.highlighted || fileItem.hovered) ? Sh.Theme.primaryForeground : Sh.Theme.mutedForeground
                }
            }
            background: Rectangle {
                radius: Math.max(0, Sh.Theme.radiusLg - Sh.Theme.space1 - 1)
                border.width: 0
                antialiasing: true
                color: (fileItem.highlighted || fileItem.hovered) ? Sh.Theme.primary : "transparent"
            }
        }
        Action {
            text: "Settings…"
            onTriggered: root.settingsRequested()
        }
        Action {
            text: "&Dictionaries…"
            onTriggered: root.dictionariesRequested()
        }
        Action {
            text: "&Quit"
            shortcut: "Ctrl+Q"
            onTriggered: Qt.quit()
        }
    }
    Menu {
        id: helpMenu
        title: "&Help"
        font: bodyFont
        padding: Sh.Theme.space1
        background: Rectangle {
            implicitWidth: 200
            implicitHeight: 40
            color: Sh.Theme.popover
            radius: Sh.Theme.radiusLg
            border.width: 1
            border.color: Sh.Theme.border
        }
        // Highlight-free list: the style's ListView highlight
        // (blue) showed through our translucent item wash.
        contentItem: ListView {
            implicitHeight: contentHeight
            implicitWidth: { // widest delegate (list alone reports 0)
                let w = 0
                for (let i = 0; i < count; i++) {
                    const it = itemAtIndex(i)
                    if (it && it.implicitWidth > w)
                        w = it.implicitWidth
                }
                return w
            }
            model: helpMenu.contentModel
            interactive: Window.window ? contentHeight + helpMenu.topPadding + helpMenu.bottomPadding > helpMenu.height : false
            clip: true
            currentIndex: helpMenu.currentIndex
            ScrollIndicator.vertical: ScrollIndicator {}
        }
        delegate: MenuItem {
            id: helpItem
            // QML Action has no visible property: hide the manual
            // update check at the delegate for unset builds.
            visible: helpItem.text.indexOf("Updates") === -1 || root.updateChecksEnabled
            implicitHeight: 28 * Sh.Theme.uiScale
            leftPadding: Sh.Theme.space2
            rightPadding: Sh.Theme.space2
            topPadding: 0
            bottomPadding: 0
            contentItem: RowLayout {
                spacing: Sh.Theme.space2
                Label {
                    text: helpItem.text.replace("&", "")
                    font: Qt.font({
                        family: Sh.Theme.fontSans,
                        pixelSize: Sh.Theme.textXs
                    })
                    color: (helpItem.highlighted || helpItem.hovered) ? Sh.Theme.primaryForeground : Sh.Theme.foreground
                    Layout.fillWidth: true
                }
                Label {
                    text: helpItem.action?.shortcut ? String(helpItem.action.shortcut) : ""
                    font: Qt.font({
                        family: Sh.Theme.fontSans,
                        pixelSize: 10 * Sh.Theme.uiScale,
                        letterSpacing: 1 * Sh.Theme.uiScale
                    })
                    color: (helpItem.highlighted || helpItem.hovered) ? Sh.Theme.primaryForeground : Sh.Theme.mutedForeground
                }
            }
            background: Rectangle {
                radius: Math.max(0, Sh.Theme.radiusLg - Sh.Theme.space1 - 1)
                border.width: 0
                antialiasing: true
                color: (helpItem.highlighted || helpItem.hovered) ? Sh.Theme.primary : "transparent"
            }
        }
        Action {
            text: "&About"
            onTriggered: root.aboutRequested()
        }
        Action {
            text: "About &Qt"
            onTriggered: root.aboutQtRequested()
        }
        Action {
            text: "Check for &Updates…"
            onTriggered: root.checkUpdatesRequested()
        }
        Action {
            text: "Test Update &Replacement…"
            onTriggered: root.testReplacementRequested()
        }
    }
}
