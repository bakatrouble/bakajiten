// Toolbar strip extracted from DictionaryView: affix toggles,
// handwriting button, search field (romaji->kana IME conversion,
// 200 ms live-search debounce), mode toggle, and scope combo
// over the window background. rawInput and IME state stay on the host
// (DictionaryView); this row writes host.rawInput.
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Shadcn as Sh

Item {
    id: root

    property var host
    property var dict
    property var shaper
    property alias searchField: searchField
    property alias recogButton: recogButton

    function ink() {
        return Sh.Theme.foreground.toString()
    }

    Layout.fillWidth: true
    Layout.preferredHeight: 34 * Sh.Theme.uiScale
    Layout.maximumHeight: 34 * Sh.Theme.uiScale
    Layout.topMargin: Sh.Theme.space1
    // Stable intrinsic width for the main window's minimumWidth:
    // the toolbar's fixed-size controls plus the field's fixed
    // implicit width (below), independent of typed text.
    implicitWidth: toolbarRow.implicitWidth + 2 * Sh.Theme.space2
    RowLayout {
        id: toolbarRow
        anchors.fill: parent
        anchors.leftMargin: Sh.Theme.space2
        anchors.rightMargin: Sh.Theme.space2
        spacing: Sh.Theme.space2

        Sh.ButtonGroup {
            Layout.preferredHeight: 30 * Sh.Theme.uiScale
            Layout.maximumHeight: 30 * Sh.Theme.uiScale
            Layout.alignment: Qt.AlignVCenter
            Sh.Button {
                id: suffixButton
                variant: Sh.Button.Outline
                size: Sh.Button.IconLg
                iconGlyphSize: Math.round(24 * Sh.Theme.uiScale)
                iconName: shaper.icon("suffix", checked ? Sh.Theme.primaryForeground.toString() : root.ink())
                checkable: true
                checked: dict.suffixOn
                ToolTip.text: "Suffix search (matches end of words)"
                ToolTip.visible: hovered
                implicitWidth: 30 * Sh.Theme.uiScale
                implicitHeight: 30 * Sh.Theme.uiScale
                onToggled: {
                    dict.suffixOn = checked
                    dict.submit_search(host.rawInput)
                }
            }
            Sh.Button {
                id: prefixButton
                variant: Sh.Button.Outline
                size: Sh.Button.IconLg
                iconGlyphSize: Math.round(24 * Sh.Theme.uiScale)
                iconName: shaper.icon("prefix", checked ? Sh.Theme.primaryForeground.toString() : root.ink())
                checkable: true
                checked: dict.prefixOn
                ToolTip.text: "Prefix search (matches start of words)"
                ToolTip.visible: hovered
                implicitWidth: 30 * Sh.Theme.uiScale
                implicitHeight: 30 * Sh.Theme.uiScale
                onToggled: {
                    dict.prefixOn = checked
                    dict.submit_search(host.rawInput)
                }
            }
        }
        Sh.Button {
            id: recogButton
            objectName: "recogButton"
            variant: Sh.Button.Outline
            size: Sh.Button.IconLg
            iconGlyphSize: Math.round(24 * Sh.Theme.uiScale)
            iconName: shaper.icon("pen", checked ? Sh.Theme.primaryForeground.toString() : root.ink())
            checkable: true
            // Clicks must not steal the field (Qt parity: TabFocus
            // keeps keyboard access; a focus move would drop the
            // query selection the next strip pick must replace).
            focusPolicy: Qt.TabFocus
            ToolTip.text: "Handwriting input"
            ToolTip.visible: hovered
            implicitWidth: 30 * Sh.Theme.uiScale
            implicitHeight: 30 * Sh.Theme.uiScale
            Layout.preferredWidth: 30 * Sh.Theme.uiScale
            Layout.preferredHeight: 30 * Sh.Theme.uiScale
            Layout.maximumWidth: 30 * Sh.Theme.uiScale
            Layout.maximumHeight: 30 * Sh.Theme.uiScale
            onClicked: {
                host.openRecognizer()
                searchField.forceActiveFocus()
            }
        }
        Sh.Input {
            id: searchField
            objectName: "searchField"
            Layout.fillWidth: true
            // Fixed implicit/minimum width so the toolbar (and the
            // window minimum derived from it) does not grow with
            // the typed query.
            implicitWidth: 200 * Sh.Theme.uiScale
            Layout.minimumWidth: 200 * Sh.Theme.uiScale
            // Same height as the toggle buttons.
            Layout.preferredHeight: 30 * Sh.Theme.uiScale
            Layout.maximumHeight: 30 * Sh.Theme.uiScale
            Layout.alignment: Qt.AlignVCenter
            verticalAlignment: Text.AlignVCenter
            hoverEnabled: true
            // Styles don't reliably shape the I-beam over the text
            // area, so set it on the content item explicitly.
            Component.onCompleted: contentItem.cursorShape = Qt.IBeamCursor
            font: Qt.font({
                family: Sh.Theme.fontSans,
                pixelSize: 16 * Sh.Theme.uiScale
            })
            // Composition modal (Qt parity): while the run at the
            // cursor is pending, cursor moves (clicks, arrows)
            // snap back instead of entering the pending run — the
            // conversion machine splits at the cursor, so a move
            // would corrupt the raw/display mapping. Text changes
            // (edits, conversion writes) re-anchor freely; the
            // _imeGuard flag covers programmatic sets in convertKey.
            property bool _imeGuard: false
            property int _lastCursor: 0
            property string _lastText: ""
            onCursorPositionChanged: {
                if (!dict.japanese || _imeGuard) {
                    _lastCursor = cursorPosition
                    _lastText = text
                    return
                }
                if (text === _lastText && cursorPosition !== _lastCursor && dict.ime_pending_at(text, _lastCursor)) {
                    select(_lastCursor, _lastCursor)
                } else {
                    _lastCursor = cursorPosition
                    _lastText = text
                }
            }
            Sh.Button {
                id: clearButton
                variant: Sh.Button.Ghost
                size: Sh.Button.Icon
                iconGlyphSize: Math.round(17 * Sh.Theme.uiScale)
                iconName: shaper.icon("close", root.ink())
                visible: searchField.text !== ""
                ToolTip.text: "Clear search"
                ToolTip.visible: hovered
                anchors.right: parent.right
                anchors.rightMargin: 4
                anchors.verticalCenter: parent.verticalCenter
                width: 21 * Sh.Theme.uiScale
                height: 21 * Sh.Theme.uiScale
                implicitWidth: 21 * Sh.Theme.uiScale
                implicitHeight: 21 * Sh.Theme.uiScale
                onClicked: {
                    host.rawInput = ""
                    searchField.clear()
                    searchField.forceActiveFocus()
                    dict.submit_search("")
                }
            }
            // Live search with 200 ms debounce (SearchStore parity).
            // Japanese mode converts per keystroke below (KanaInput
            // parity); this only re-syncs the buffer verbatim —
            // re-deriving would commit a mid-line pending run.
            onTextEdited: {
                host.rawInput = text
                liveTimer.restart()
            }
            Timer {
                id: liveTimer
                interval: 200
                onTriggered: {
                    // Partial morae stay display-only until they
                    // settle; the settling keystroke restarts the
                    // timer and searches then.
                    if (dict.japanese && dict.ime_pending_at(searchField.text, searchField.cursorPosition))
                        return
                    dict.submit_search(host.rawInput)
                }
            }
            onAccepted: dict.submit_search(host.rawInput)
            // Single conversion entry point (KanaInput parity), shared
            // by live keystrokes and the headless self-test below:
            // returns true when the key was consumed.
            function convertKey(keyText, keyCode, modifiers) {
                // Meaning mode edits verbatim: no conversion, no modal.
                if (!dict.japanese)
                    return false
                // Shortcuts go native (select-all, paste, ...):
                // conversion only handles bare keystrokes, like the
                // desktop modifier guard.
                if (modifiers & (Qt.ControlModifier | Qt.AltModifier | Qt.MetaModifier))
                    return false
                // Backspace deletes one display character whole
                // natively (selection included) — never
                // un-converts; the buffer re-syncs below.
                if (keyCode === Qt.Key_Backspace)
                    return false
                const selStart = searchField.selectionStart
                const selEnd = searchField.selectionEnd
                if (selStart !== selEnd && /^[A-Za-z\-/]$/.test(keyText)) {
                    // Selection replace through the tested state
                    // machine (drop-then-type, modal-gated inside).
                    const r = dict.ime_replace(searchField.text, selStart, selEnd, searchField.cursorPosition, keyText)
                    if (!r.handled)
                        return false
                    _imeGuard = true
                    searchField.text = r.text
                    searchField.cursorPosition = r.cursor
                    _imeGuard = false
                    host.rawInput = r.text
                    liveTimer.restart()
                    return true
                }
                const r = dict.ime_key(searchField.text, searchField.cursorPosition, keyText)
                if (!r.handled)
                    return false
                _imeGuard = true
                searchField.text = r.text
                searchField.cursorPosition = r.cursor
                _imeGuard = false
                host.rawInput = r.text
                liveTimer.restart()
                return true
            }
            Keys.onPressed: event => {
                event.accepted = searchField.convertKey(event.text, event.key, event.modifiers)
            }
        }
        Sh.ButtonGroup {
            Layout.preferredHeight: 30 * Sh.Theme.uiScale
            Layout.maximumHeight: 30 * Sh.Theme.uiScale
            Layout.alignment: Qt.AlignVCenter
            Sh.Button {
                variant: Sh.Button.Outline
                size: Sh.Button.IconLg
                iconGlyphSize: Math.round(24 * Sh.Theme.uiScale)
                iconName: shaper.icon("kana", checked ? Sh.Theme.primaryForeground.toString() : root.ink())
                checkable: true
                checked: dict.japanese
                ToolTip.text: "Search by Japanese"
                ToolTip.visible: hovered
                implicitWidth: 30 * Sh.Theme.uiScale
                implicitHeight: 30 * Sh.Theme.uiScale
                onClicked: {
                    dict.set_mode(true)
                    host.rawInput = ""
                    searchField.clear()
                }
            }
            Sh.Button {
                variant: Sh.Button.Outline
                size: Sh.Button.IconLg
                iconGlyphSize: Math.round(24 * Sh.Theme.uiScale)
                iconName: shaper.icon("latin", checked ? Sh.Theme.primaryForeground.toString() : root.ink())
                checkable: true
                checked: !dict.japanese
                ToolTip.text: "Search by meaning"
                ToolTip.visible: hovered
                implicitWidth: 30 * Sh.Theme.uiScale
                implicitHeight: 30 * Sh.Theme.uiScale
                onClicked: {
                    dict.set_mode(false)
                    host.rawInput = ""
                    searchField.clear()
                }
            }
        }
        Sh.Select {
            id: scopeCombo
            ToolTip.text: "Dictionary scope"
            ToolTip.visible: hovered
            font: Qt.font({
                family: Sh.Theme.fontSans,
                pointSize: 10 * Sh.Theme.uiScale
            })
            Layout.preferredHeight: 30 * Sh.Theme.uiScale
            Layout.maximumHeight: 30 * Sh.Theme.uiScale
            Layout.preferredWidth: 120 * Sh.Theme.uiScale
            Layout.alignment: Qt.AlignVCenter
            model: ["English", "Names", "Kokugo"]
            onActivated: index => dict.set_scope(index)
        }
    }
}
