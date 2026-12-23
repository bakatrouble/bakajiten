// Main window: QMainWindow shell port (MainWindow.ui).
// Central widget is DictionaryView; File menu holds Settings,
// Dictionaries and Quit (Widgets parity); theme + scale apply live.
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import bakajiten_qtbridge
import Shadcn as Sh

ApplicationWindow {
    id: root
    width: 1100
    height: 750
    // Minimum width follows the design width at the UI scale
    // (dialogs use the same floor): toolbar controls and fonts
    // grow with uiScale, so a fixed 1100px floor would squeeze
    // the search row at high scale.
    minimumWidth: 1100 * Sh.Theme.uiScale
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
    property alias dictsDialog: dictsDialogObj
    property alias settingsDialog: settingsDialog
    property alias aboutDialog: aboutDialog
    property alias aboutQtDialog: aboutQtDialog
    property alias hoverCard: hoverCard
    property alias fileMenu: appMenuBar.fileMenu
    // CJK face (OFL, see fonts/LICENSE-OFL.txt): embedded in
    // the bundle for release; debug/test builds load the
    // sidecar file instead (cjkFontUrl from Rust, empty =
    // bundle path). Once loaded it becomes the Shadcn body
    // font family so Japanese glyphs never ride the system
    // fallback chain.
    // Generated icon font (build_iconfont.rs); registers the
    // "bakajiten-icons" family SvgIcon glyphs render with.
    FontLoader {
        id: iconFontLoader
        source: "qrc:/qt/qml/bakajiten/qml/fonts/bakajiten-icons.ttf"
    }
    FontLoader {
        id: cjkFontLoader
        source: root.cjkFontUrl !== "" ? root.cjkFontUrl : "qrc:/qt/qml/bakajiten/qml/fonts/NotoSansCJK-Regular.ttc"
        onNameChanged: {
            // FontLoader.name is the spaceless face name
            // ("NotoSansCJKJP"), which Canvas 2D rejects; the
            // font-database family has spaces. Same bundled
            // file in debug (sidecar) and release (bundle).
            if (name)
                Sh.Theme.fontBodyOverride = "Noto Sans CJK JP"
        }
    }

    DictionaryBackend {
        id: dictBackend
    }
    // Palette probe: ApplicationWindow itself exposes no palette.
    Control {
        id: paletteProbe
        visible: false
    }
    RecognizerBackend {
        id: recogBackend
    }
    SettingsBackend {
        id: settingsBackend
    }
    DataBackend {
        id: dataBackend
    }
    KanjiBackend {
        id: kanjiBackend
    }
    ShapeBackend {
        id: shapeBackend
    }
    WordsBackend {
        id: wordsBackend
    }

    menuBar: AppMenuBar {
        id: appMenuBar
        onSettingsRequested: settingsDialog.openDialog()
        onDictionariesRequested: dictsDialog.openDialog()
        onAboutRequested: aboutDialog.open()
        onAboutQtRequested: aboutQtDialog.open()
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
        function onVisibleChanged() {
            dictView.recogButton.checked = recogPanel.visible
        }
    }
    // Table-click dismiss: pressing a results cell closes the
    // recognizer panel (via the table's own pressed signal, so
    // wheel scrolling and text selection are unaffected). Every
    // other widget (search field, buttons, article) leaves the
    // panel open; it also closes via the pen toggle or its own
    // close button.
    Connections {
        target: dictView.resultsTable
        function onPressed() {
            recogPanel.visible = false
        }
    }

    SettingsDialog {
        id: settingsDialog
        objectName: "settingsDialog"
        transientParent: root
        backend: settingsBackend
        onAcceptedSettings: {
            Sh.Theme.uiScale = settingsBackend.appliedScale
            root.applyThemeMode(settingsBackend.theme)
            dictView.refreshReadings()
        }
    }
    DictionariesDialog {
        id: dictsDialogObj
        objectName: "dictionariesDialog"
        transientParent: root
        backend: dataBackend
    }
    KanjiDialog {
        id: kanjiDialog
        objectName: "kanjiDialog"
        transientParent: root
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
        transientParent: root
        modal: true
        popupType: Popup.Window
        cornerRadius: 0
        showHeader: false
        readonly property real contentMinWidth: Math.max(360 * Sh.Theme.uiScale, aboutLabel.implicitWidth + 2 * Sh.Theme.space4, aboutFooterRow.implicitWidth + 2 * Sh.Theme.space4)
        width: contentMinWidth
        minimumWidth: contentMinWidth
        height: aboutLabel.implicitHeight + aboutFooterRow.implicitHeight + 4 * Sh.Theme.space4
        Label {
            id: aboutLabel
            text: "bakajiten — Japanese dictionary (Qt Quick port)."
        }
        footerContent: RowLayout {
            id: aboutFooterRow
            Item {
                Layout.fillWidth: true
            }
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
        transientParent: root
        modal: true
        popupType: Popup.Window
        cornerRadius: 0
        showHeader: false
        readonly property real contentMinWidth: Math.max(360 * Sh.Theme.uiScale, aboutQtLabel.implicitWidth + 2 * Sh.Theme.space4, aboutQtFooterRow.implicitWidth + 2 * Sh.Theme.space4)
        width: contentMinWidth
        minimumWidth: contentMinWidth
        height: aboutQtLabel.implicitHeight + aboutQtFooterRow.implicitHeight + 4 * Sh.Theme.space4
        Label {
            id: aboutQtLabel
            text: "Built with Qt Quick and Rust."
        }
        footerContent: RowLayout {
            id: aboutQtFooterRow
            Item {
                Layout.fillWidth: true
            }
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
        let dark = mode === "dark" ? true : mode === "light" ? false : root.systemDark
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
        // Accent orange darker than shadcn amber primary,
        // half-opaque (alpha 0x80), white foreground ink.
        Sh.Theme.setToken("primary", "#8092400E", true)
        Sh.Theme.setToken("primary", "#8078350F", false)
        Sh.Theme.setToken("primaryForeground", "#FFFFFF", true)
        Sh.Theme.setToken("primaryForeground", "#FFFFFF", false)
        // The shadcn modal backdrop replaces captured content
        // with a shader blur; the blur .qsb shaders are not
        // vendored, so the capture renders nothing and the
        // hidden original leaves a blank window. Blur off keeps
        // the plain scrim dim (capture skipped entirely).
        Sh.Theme.overlayBlur = 0
        settingsBackend.reload()
        Sh.Theme.uiScale = settingsBackend.appliedScale > 0 ? settingsBackend.appliedScale : 1.0
        dictBackend.submit_search("")
        let w = paletteProbe.palette.window
        root.systemDark = (0.299 * w.r + 0.587 * w.g + 0.114 * w.b) < 0.5
        root.applyThemeMode(settingsBackend.theme)
        dataBackend.refresh()
        // Missing required artifacts open Dictionaries on startup —
        // nothing downloads without a click.
        if (dataBackend.missing_required().length > 0)
            dictsDialog.openDialog()
    }
}
