// Toolbar strip extracted from DictionaryView: affix toggles,
// handwriting button, search field (romaji->kana IME conversion,
// 200 ms live-search debounce), mode toggle, and scope combo
// over the bar surface. rawInput and IME state stay on the host
// (DictionaryView); this row writes host.rawInput.
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Rectangle {
    id: root

    property var host
    property var dict
    property var shaper
    property var theme
    property alias searchField: searchField
    property alias recogButton: recogButton

    function ink() {
        return theme.fontPrimaryColor.toString()
    }

        Layout.fillWidth: true
        Layout.preferredHeight: theme.toolbarHeight
        Layout.maximumHeight: theme.toolbarHeight
        Layout.topMargin: theme.spacingSmall
        color: theme.backgroundSecondary
        RowLayout {
            anchors.fill: parent
            anchors.leftMargin: theme.spacingSmall
            anchors.rightMargin: theme.spacingSmall
            spacing: theme.spacingSmall

        MButton {
            id: suffixButton
            theme: root.theme
            iconSource: shaper.icon("suffix", root.ink())
            checkable: true
            checked: dict.suffixOn
            flat: true
            ToolTip.text: "Suffix search (matches end of words)"
            ToolTip.visible: hovered
            Layout.preferredWidth: theme.toolButtonBox
            Layout.preferredHeight: theme.toolButtonBox
            Layout.maximumWidth: theme.toolButtonBox
            Layout.maximumHeight: theme.toolButtonBox
            minWidth: theme.toolButtonBox
            buttonHeight: theme.toolButtonBox
            onToggled: { dict.suffixOn = checked; dict.submit_search(host.rawInput) }
        }
        MButton {
            id: prefixButton
            theme: root.theme
            iconSource: shaper.icon("prefix", root.ink())
            checkable: true
            checked: dict.prefixOn
            flat: true
            ToolTip.text: "Prefix search (matches start of words)"
            ToolTip.visible: hovered
            Layout.preferredWidth: theme.toolButtonBox
            Layout.preferredHeight: theme.toolButtonBox
            Layout.maximumWidth: theme.toolButtonBox
            Layout.maximumHeight: theme.toolButtonBox
            minWidth: theme.toolButtonBox
            buttonHeight: theme.toolButtonBox
            onToggled: { dict.prefixOn = checked; dict.submit_search(host.rawInput) }
        }
        MButton {
            id: recogButton
            theme: root.theme
            iconSource: shaper.icon("pen", root.ink())
            checkable: true
            flat: true
            // Clicks must not steal the field (Qt parity: TabFocus
            // keeps keyboard access; a focus move would drop the
            // query selection the next strip pick must replace).
            focusPolicy: Qt.TabFocus
            ToolTip.text: "Handwriting input"
            ToolTip.visible: hovered
            Layout.preferredWidth: theme.toolButtonBox
            Layout.preferredHeight: theme.toolButtonBox
            Layout.maximumWidth: theme.toolButtonBox
            Layout.maximumHeight: theme.toolButtonBox
            minWidth: theme.toolButtonBox
            buttonHeight: theme.toolButtonBox
            onClicked: { host.openRecognizer(); searchField.forceActiveFocus() }
        }
        TextField {
            id: searchField
            objectName: "searchField"
            Layout.fillWidth: true
            // Full toolbar height: the CJK fallback font's line
            // box overflows a 32px field (glyphs clip at the top),
            // and the Breeze/Windows styles top-anchor the text,
            // so a small top padding optically centers it.
            Layout.preferredHeight: 40
            Layout.maximumHeight: 40
            topPadding: 6
            Layout.alignment: Qt.AlignVCenter
            verticalAlignment: Text.AlignVCenter
            hoverEnabled: true
            // Styles don't reliably shape the I-beam over the text
            // area, so set it on the content item explicitly.
            Component.onCompleted: contentItem.cursorShape = Qt.IBeamCursor
            font: theme.searchFont
            color: theme.fontPrimaryColor
            placeholderTextColor: theme.fontSecondaryColor
            leftPadding: 8
            // Clear affordance lives inside the field
            // (QLineEdit clearButtonEnabled parity).
            rightPadding: clearButton.visible ? clearButton.width + 10 : 8
            background: Rectangle {
                radius: theme.radius
                border.width: theme.borderWidth
                border.color: theme.strokeColor
                color: theme.textFieldColor
            }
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
                if (text === _lastText && cursorPosition !== _lastCursor
                        && dict.ime_pending_at(text, _lastCursor)) {
                    select(_lastCursor, _lastCursor)
                } else {
                    _lastCursor = cursorPosition
                    _lastText = text
                }
            }
            MButton {
                id: clearButton
                theme: root.theme
                flat: true
                iconSource: shaper.icon("close", root.ink())
                // 28px box keeps the 20px glyph (24 would leave 2px).
                iconSize: 20
                visible: searchField.text !== ""
                ToolTip.text: "Clear search"
                ToolTip.visible: hovered
                anchors.right: parent.right
                anchors.rightMargin: 4
                anchors.verticalCenter: parent.verticalCenter
                width: 28
                height: 28
                minWidth: 28
                buttonHeight: 28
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
                    if (dict.japanese
                        && dict.ime_pending_at(searchField.text, searchField.cursorPosition))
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
                    const r = dict.ime_replace(
                        searchField.text, selStart, selEnd,
                        searchField.cursorPosition, keyText)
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
        MButton {
            theme: root.theme
            iconSource: shaper.icon("kana", root.ink())
            checkable: true
            checked: dict.japanese
            flat: true
            ToolTip.text: "Search by Japanese"
            ToolTip.visible: hovered
            Layout.preferredWidth: theme.toolButtonBox
            Layout.preferredHeight: theme.toolButtonBox
            Layout.maximumWidth: theme.toolButtonBox
            Layout.maximumHeight: theme.toolButtonBox
            minWidth: theme.toolButtonBox
            buttonHeight: theme.toolButtonBox
            onClicked: { dict.set_mode(true); host.rawInput = ""; searchField.clear() }
        }
        MButton {
            theme: root.theme
            iconSource: shaper.icon("latin", root.ink())
            checkable: true
            checked: !dict.japanese
            flat: true
            ToolTip.text: "Search by meaning"
            ToolTip.visible: hovered
            Layout.preferredWidth: theme.toolButtonBox
            Layout.preferredHeight: theme.toolButtonBox
            Layout.maximumWidth: theme.toolButtonBox
            Layout.maximumHeight: theme.toolButtonBox
            minWidth: theme.toolButtonBox
            buttonHeight: theme.toolButtonBox
            onClicked: { dict.set_mode(false); host.rawInput = ""; searchField.clear() }
        }
        ComboBox {
            id: scopeCombo
            ToolTip.text: "Dictionary scope"
            ToolTip.visible: hovered
            font: theme.bodyFont
            // Breeze combo parity: 1px bordered field-height box
            // matching the search field (not a borderless label).
            Layout.preferredHeight: 40
            Layout.maximumHeight: 40
            Layout.alignment: Qt.AlignVCenter
            leftPadding: 8
            // Room for the dropdown indicator inside the box;
            // at 8px it overflowed past the right border.
            rightPadding: 28
            background: Rectangle {
                radius: theme.radius
                border.width: theme.borderWidth
                border.color: theme.strokeColor
                color: theme.textFieldColor
            }
            // Popup list follows the app theme (never the OS
            // palette): light theme keeps dark-text-on-light,
            // dark theme the reverse.
            palette.button: theme.textFieldColor
            palette.buttonText: theme.fontPrimaryColor
            palette.window: theme.popupColor
            palette.windowText: theme.fontPrimaryColor
            palette.text: theme.fontPrimaryColor
            palette.highlight: theme.accentColor
            palette.highlightedText: theme.whiteColor
            model: ["English", "Names", "Kokugo"]
            onActivated: index => dict.set_scope(index)
        }
        }
}
