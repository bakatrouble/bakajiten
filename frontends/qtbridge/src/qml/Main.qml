// Main window: QMainWindow shell port (MainWindow.ui).
// Central widget is DictionaryView; File menu holds Settings,
// Dictionaries and Quit (Widgets parity); theme + scale apply live.
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtTest
import bakajiten_qtbridge
import Shadcn as Sh

ApplicationWindow {
    id: root
    width: 1100
    height: 750
    visible: true
    title: "bakajiten"
    color: Sh.Theme.background
    onActiveChanged: {
        if (!active)
            mainHover.hideNow()
    }

    // Set from Rust at startup (debug/test sidecar path; empty in
    // release, where the font ships inside the QML bundle).
    property string cjkFontUrl: ""

    // Dialog/hover refs for the offscreen probe harness
    // (ProbeMain.qml, tests/qml_probe.rs): popups are not
    // reachable by walking the child tree, so the test-only
    // wrapper binds these. Production code uses the ids.
    property alias kanjiDialog: kanjiDialog
    property alias dictsDialog: dictsDialog
    property alias settingsDialog: settingsDialog
    property alias aboutDialog: aboutDialog
    property alias aboutQtDialog: aboutQtDialog
    property alias hoverCard: hoverCard
    property alias fileMenu: fileMenu
    // CJK face (OFL, see fonts/LICENSE-OFL.txt): embedded in
    // the bundle for release; debug/test builds load the
    // sidecar file instead (cjkFontUrl from Rust, empty =
    // bundle path). Once loaded it becomes the Shadcn body
    // font family so Japanese glyphs never ride the system
    // fallback chain.
    FontLoader {
        id: cjkFontLoader
        source: root.cjkFontUrl !== "" ? root.cjkFontUrl
                                       : "qrc:/qt/qml/bakajiten/qml/fonts/NotoSansCJK-Regular.ttc"
        onNameChanged: {
            // FontLoader.name is the spaceless face name
            // ("NotoSansCJKJP"), which Canvas 2D rejects; the
            // font-database family has spaces. Same bundled
            // file in debug (sidecar) and release (bundle).
            if (name)
                Sh.Theme.fontBodyOverride = "Noto Sans CJK JP"
        }
    }
    readonly property font uiBodyFont: Qt.font({ family: Sh.Theme.fontSans, pointSize: 10 * Sh.Theme.uiScale })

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
        font: root.uiBodyFont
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
                font: root.uiBodyFont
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
            font: root.uiBodyFont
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
                    var w = 0
                    for (var i = 0; i < count; i++) {
                        const it = itemAt(i)
                        if (it && it.implicitWidth > w)
                            w = it.implicitWidth
                    }
                    return w
                }
                model: fileMenu.contentModel
                interactive: Window.window
                             ? contentHeight + fileMenu.topPadding + fileMenu.bottomPadding > fileMenu.height
                             : false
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
                        font: Qt.font({ family: Sh.Theme.fontSans, pixelSize: Sh.Theme.textXs })
                        color: (fileItem.highlighted || fileItem.hovered) ? Sh.Theme.primaryForeground : Sh.Theme.foreground
                        Layout.fillWidth: true
                    }
                    Label {
                        text: fileItem.action?.shortcut ? String(fileItem.action.shortcut) : ""
                        font: Qt.font({ family: Sh.Theme.fontSans, pixelSize: 10 * Sh.Theme.uiScale, letterSpacing: 1 * Sh.Theme.uiScale })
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
            id: helpMenu
            title: "&Help"
            font: root.uiBodyFont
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
                    var w = 0
                    for (var i = 0; i < count; i++) {
                        const it = itemAt(i)
                        if (it && it.implicitWidth > w)
                            w = it.implicitWidth
                    }
                    return w
                }
                model: helpMenu.contentModel
                interactive: Window.window
                             ? contentHeight + helpMenu.topPadding + helpMenu.bottomPadding > helpMenu.height
                             : false
                clip: true
                currentIndex: helpMenu.currentIndex
                ScrollIndicator.vertical: ScrollIndicator {}
            }
            delegate: MenuItem {
                id: helpItem
                implicitHeight: 28 * Sh.Theme.uiScale
                leftPadding: Sh.Theme.space2
                rightPadding: Sh.Theme.space2
                topPadding: 0
                bottomPadding: 0
                contentItem: RowLayout {
                    spacing: Sh.Theme.space2
                    Label {
                        text: helpItem.text.replace("&", "")
                        font: Qt.font({ family: Sh.Theme.fontSans, pixelSize: Sh.Theme.textXs })
                        color: (helpItem.highlighted || helpItem.hovered) ? Sh.Theme.primaryForeground : Sh.Theme.foreground
                        Layout.fillWidth: true
                    }
                    Label {
                        text: helpItem.action?.shortcut ? String(helpItem.action.shortcut) : ""
                        font: Qt.font({ family: Sh.Theme.fontSans, pixelSize: 10 * Sh.Theme.uiScale, letterSpacing: 1 * Sh.Theme.uiScale })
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
    }

    DictionaryView {
        id: dictView
        anchors.fill: parent
        hover: mainHover
        dict: dictBackend
        shaper: shapeBackend
        recog: recogBackend
        kanji: kanjiBackend
        onOpenRecognizer: recogPanel.toggleUnder(recogButtonGlobalPos())
        onOpenKanji: ch => kanjiDialog.openFor(ch)
        onOpenSettings: settingsDialog.openDialog()
    }

    RecognizerPanel {
        id: recogPanel
        hover: mainHover
        backend: recogBackend
        dict: dictBackend
        shaper: shapeBackend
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
        objectName: "settingsDialog"
        backend: settingsBackend
        onAcceptedSettings: {
            Sh.Theme.uiScale = settingsBackend.appliedScale
            root.applyThemeMode(settingsBackend.theme)
            dictView.refreshReadings()
        }
    }
    DictionariesDialog {
        id: dictsDialog
        objectName: "dictionariesDialog"
        backend: dataBackend
    }
    KanjiDialog {
        id: kanjiDialog
        objectName: "kanjiDialog"
        kanji: kanjiBackend
        dict: dictBackend
        recog: recogBackend
        words: wordsBackend
        shaper: shapeBackend
        bgColor: Sh.Theme.background
        onWordRequested: text => dictView.submitText(text)
    }

    Sh.Dialog {
        id: aboutDialog
        objectName: "aboutDialog"
        title: "About bakajiten"
        modal: true
        popupType: Popup.Window
        cornerRadius: 0
        showHeader: false
        anchors.centerIn: parent
        Label { text: "bakajiten — Japanese dictionary (Qt Quick port)." }
        footerContent: RowLayout {
            Item { Layout.fillWidth: true }
            Sh.Button {
                variant: Sh.Button.Default
                text: "OK"
                onClicked: aboutDialog.close()
            }
        }
    }
    Sh.Dialog {
        id: aboutQtDialog
        objectName: "aboutQtDialog"
        title: "About Qt"
        modal: true
        popupType: Popup.Window
        cornerRadius: 0
        showHeader: false
        anchors.centerIn: parent
        Label { text: "Built with Qt Quick and Rust." }
        footerContent: RowLayout {
            Item { Layout.fillWidth: true }
            Sh.Button {
                variant: Sh.Button.Default
                text: "OK"
                onClicked: aboutQtDialog.close()
            }
        }
    }

    // System palette probe, taken once at startup (the OS theme
    // does not change under a running session): "system" theme
    // mode follows this, "light"/"dark" override it.
    property bool systemDark: true
    function applyThemeMode(mode) {
        var dark = mode === "dark" ? true : mode === "light" ? false : root.systemDark
        Sh.Theme.dark = dark
        dictBackend.darkTheme = dark
    }

    Component.onCompleted: {
        // Pre-shadcn window background (Audacity-derived Theme
        // surfaces): dark #2C2C2C / light #F8F8F9, kept over the
        // shadcn defaults (#0a0a0a / #ffffff).
        Sh.Theme.setToken("background", "#2C2C2C", true)
        Sh.Theme.setToken("background", "#F8F8F9", false)
        // Popover (dialogs + table surface) brighter than the
        // shadcn default #171717 in dark; light stays white.
        Sh.Theme.setToken("popover", "#262626", true)
        // Accent orange darker than shadcn amber primary:
        // pre-shadcn accent pair; foreground ink is the
        // window background color (knockout on the fill).
        Sh.Theme.setToken("primary", "#D97706", true)
        Sh.Theme.setToken("primary", "#B45309", false)
        Sh.Theme.setToken("primaryForeground", "#2C2C2C", true)
        Sh.Theme.setToken("primaryForeground", "#F8F8F9", false)
        // The shadcn modal backdrop replaces captured content
        // with a shader blur; the blur .qsb shaders are not
        // vendored, so the capture renders nothing and the
        // hidden original leaves a blank window. Blur off keeps
        // the plain scrim dim (capture skipped entirely).
        Sh.Theme.overlayBlur = 0
        settingsBackend.reload()
        Sh.Theme.uiScale = settingsBackend.appliedScale > 0 ? settingsBackend.appliedScale : 1.0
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
