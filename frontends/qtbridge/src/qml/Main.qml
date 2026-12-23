// Main window: QMainWindow shell port (MainWindow.ui).
// Central widget is DictionaryView; File menu holds Settings,
// Dictionaries and Quit (Widgets parity); theme + scale apply live.
import QtQuick
import QtQuick.Controls
import QtQuick.Window
import QtQuick.Layouts
import bakajiten_qtbridge
import Shadcn as Sh

ApplicationWindow {
    id: root
    width: 1100
    height: 750
    // Content-derived floor (toolbar intrinsic width via
    // DictionaryView), so the window cannot collapse past its
    // controls without reintroducing a fixed design-width floor.
    minimumWidth: dictView.implicitWidth
    visible: true
    title: "bakajiten"
    color: Sh.Theme.background
    onActiveChanged: {
        if (!active)
            mainHover.hideNow()
    }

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
    // Generated icon font (build_iconfont.rs); registers the
    // "bakajiten-icons" family SvgIcon glyphs render with.
    FontLoader {
        id: iconFontLoader
        source: "qrc:/qt/qml/bakajiten/qml/fonts/bakajiten-icons.ttf"
    }
    // Downloadable fonts (src/fonts.rs): every installed file is
    // registered; Rust installs the selected family as the
    // app-wide glyph fallback for kana/kanji/Hangul (the UI keeps
    // its own font). No selection = system fallbacks.
    FontBackend {
        id: fontBackend
    }
    // Primary (Latin) UI family; empty keeps the theme default.
    Binding {
        target: Sh.Theme
        property: "fontBodyOverride"
        value: fontBackend.latinFamily
    }
    Repeater {
        model: fontBackend
        delegate: Item {
            required property var model
            FontLoader {
                source: model.url
                onStatusChanged: {
                    if (status === FontLoader.Ready)
                        fontBackend.reapply_fallbacks()
                }
            }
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
    UpdateBackend {
        id: updateBackend
    }
    UpdateDialogs {
        backend: updateBackend
    }

    // Automatic update checks (C++ parity): shortly after
    // startup and hourly, only when the opt-out is off and this
    // build has an artifact kind. The startup timer is armed in
    // onCompleted, after settings reload.
    Timer {
        id: updateStartupTimer
        interval: 30000
        onTriggered: {
            if (settingsBackend.checkUpdates)
                updateBackend.check(false)
        }
    }
    Timer {
        interval: 3600000
        repeat: true
        running: updateBackend.artifact_enabled() && settingsBackend.checkUpdates
        onTriggered: updateBackend.check(false)
    }

    menuBar: AppMenuBar {
        id: appMenuBar
        updateChecksEnabled: updateBackend.artifact_enabled()
        onSettingsRequested: settingsDialog.openDialog()
        onDictionariesRequested: dictsDialog.openDialog()
        onAboutRequested: aboutDialog.open()
        onAboutQtRequested: aboutQtDialog.open()
        onCheckUpdatesRequested: updateBackend.check(true)
        onTestReplacementRequested: updateBackend.test_replace()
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
        backend: settingsBackend
        fonts: fontBackend
        onAcceptedSettings: {
            Sh.Theme.uiScale = settingsBackend.appliedScale
            root.applyThemeMode(settingsBackend.theme)
            dictView.refreshReadings()
        }
    }
    DictionariesDialog {
        id: dictsDialogObj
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
        readonly property real contentMinWidth: Math.max(aboutLabel.width + 2 * Sh.Theme.space4, aboutFooterRow.implicitWidth + 2 * Sh.Theme.space4)
        width: contentMinWidth
        onWidthChanged: {
            if (width < contentMinWidth)
                width = contentMinWidth
        }
        // Content copied from the Widgets About box
        // (MainWindow.cpp): version matches the crate version
        // in Cargo.toml (0.3.4).
        Label {
            id: aboutLabel
            width: 520 * Sh.Theme.uiScale
            wrapMode: Text.WordWrap
            textFormat: Text.RichText
            font: Qt.font({
                family: Sh.Theme.fontSans,
                pointSize: 10 * Sh.Theme.uiScale
            })
            text: "bakajiten 0.3.4 by <a href=\"https://github.com/bakatrouble/\">bakatrouble</a><br>Japanese dictionary lookup with handwriting recognition.<br><br>Dictionaries: <a href=\"http://www.edrdg.org/\">JMdict</a>, <a href=\"http://www.edrdg.org/\">JMnedict</a> and <a href=\"http://www.edrdg.org/\">KANJIDIC2</a> (Electronic Dictionary Research and Development Group, CC-BY-SA); kokugo entries from <a href=\"https://kaikki.org/jawiktionary/rawdata.html\">Japanese Wiktionary</a> (CC-BY-SA 4.0) and the <a href=\"https://bond-lab.github.io/wnja/\">Japanese WordNet</a> (CC-BY 4.0); JLPT levels by Jonathan Waller (<a href=\"http://www.tanos.co.uk/jlpt/\">Tanos</a>, CC-BY).<br><br>Kanji: stroke data from <a href=\"https://kanjivg.tagaini.net/\">KanjiVG</a> (CC-BY-SA 3.0).<br><br>Japanese font fallback (Windows): <a href=\"https://github.com/google/fonts\">Noto Sans JP</a> (SIL Open Font License 1.1, bundled).<br><br>Inspiration: deinflection, relevance ranking — and the interface itself — follow <a href=\"https://github.com/z1dev/zkanji\">zkanji</a> by Sólyom Zoltán (see the <a href=\"https://zkanji.wordpress.com/2011/01/09/zkanji-under-the-hood-handwriting-recognition/\">under-the-hood writeup</a>). Handwriting recognition is a clean-room reimplementation of Google's ML Kit Digital Ink Recognition (<a href=\"https://github.com/anchpop/mlkit-ink\">mlkit-ink</a>), derived by reverse engineering its shipped models.<br><br>Licensed under the GNU Lesser General Public License v3.0 (see the LICENSE file)."
            onLinkActivated: link => Qt.openUrlExternally(link)
            MouseArea {
                anchors.fill: parent
                acceptedButtons: Qt.NoButton
                hoverEnabled: true
                cursorShape: parent.hoveredLink ? Qt.PointingHandCursor : Qt.ArrowCursor
            }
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
        modal: true
        popupType: Popup.Window
        cornerRadius: 0
        showHeader: false
        anchors.centerIn: parent
        readonly property real contentMinWidth: Math.max(aboutQtLabel.width + 2 * Sh.Theme.space4, aboutQtFooterRow.implicitWidth + 2 * Sh.Theme.space4)
        width: contentMinWidth
        onWidthChanged: {
            if (width < contentMinWidth)
                width = contentMinWidth
        }
        // Qt 6.12 QMessageBox::aboutQt strings (extracted from
        // libQt6Widgets), version from the runtime.
        Label {
            id: aboutQtLabel
            width: 520 * Sh.Theme.uiScale
            wrapMode: Text.WordWrap
            textFormat: Text.RichText
            font: Qt.font({
                family: Sh.Theme.fontSans,
                pointSize: 10 * Sh.Theme.uiScale
            })
            text: "<h3>About Qt</h3><p>This program uses Qt version " + dictBackend.qt_version() + ".</p><p>Qt is a C++ toolkit for cross-platform application development.</p><p>Qt provides single-source portability across all major desktop operating systems. It is also available for embedded Linux and other embedded and mobile operating systems.</p><p>Qt is available under multiple licensing options designed to accommodate the needs of our various users.</p><p>Qt licensed under our commercial license agreement is appropriate for development of proprietary/commercial software where you do not want to share any source code with third parties or otherwise cannot comply with the terms of GNU (L)GPL.</p><p>Qt licensed under GNU (L)GPL is appropriate for the development of Qt applications provided you can comply with the terms and conditions of the respective licenses.</p><p>Please see <a href=\"https://qt.io/licensing/\">qt.io/licensing</a> for an overview of Qt licensing.</p><p>Copyright (C) The Qt Company Ltd. and other contributors.</p><p>Qt and the Qt logo are trademarks of The Qt Company Ltd.</p><p>Qt is The Qt Company Ltd. product developed as an open source project. See <a href=\"https://qt.io/\">qt.io</a> for more information.</p>"
            onLinkActivated: link => Qt.openUrlExternally(link)
            MouseArea {
                anchors.fill: parent
                acceptedButtons: Qt.NoButton
                hoverEnabled: true
                cursorShape: parent.hoveredLink ? Qt.PointingHandCursor : Qt.ArrowCursor
            }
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

    // Windowed size and maximized flag are tracked separately.
    // A maximize resizes the window before `visibility` flips, so
    // size changes only commit after a short settle and a flip to
    // Maximized discards the pending one; the flag is tracked from
    // visibility itself because windows are already hidden when
    // aboutToQuit fires.
    property int windowedWidth: 1100
    property int windowedHeight: 750
    property bool isMaximized: false
    Timer {
        id: windowedSettle
        interval: 200
        onTriggered: if (root.visibility === Window.Windowed) {
            root.windowedWidth = root.width
            root.windowedHeight = root.height
        }
    }
    onWidthChanged: windowedSettle.restart()
    onHeightChanged: windowedSettle.restart()
    onVisibilityChanged: vis => {
        if (vis === Window.Maximized) {
            windowedSettle.stop()
            isMaximized = true
        } else if (vis === Window.Windowed) {
            // Un-maximize returns to the remembered windowed size,
            // not the full-screen one the compositor last saw.
            if (isMaximized) {
                width = windowedWidth
                height = windowedHeight
            }
            isMaximized = false
            windowedSettle.restart()
        }
    }
    // Qt.quit() (File > Quit) bypasses `closing`; aboutToQuit
    // covers every exit path.
    Connections {
        target: Qt.application
        function onAboutToQuit() {
            dictBackend.save_window_state(root.windowedWidth, root.windowedHeight, root.isMaximized)
        }
    }

    Component.onCompleted: {
        let ws = dictBackend.window_state()
        root.width = ws[0]
        root.height = ws[1]
        windowedWidth = ws[0]
        windowedHeight = ws[1]
        if (ws[2] === 1) {
            root.isMaximized = true
            root.visibility = Window.Maximized
        }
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
        fontBackend.refresh()
        if (updateBackend.artifact_enabled() && settingsBackend.checkUpdates)
            updateStartupTimer.start()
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
