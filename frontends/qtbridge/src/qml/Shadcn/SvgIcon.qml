// bakajiten addition (see VENDORING.md): default icon delegate
// rendering custom SVG artwork. `name` carries the icon URL
// (our Rust shaper produces tinted data: URLs), size is the
// square edge in px; `color` is accepted for delegate-contract
// compatibility and ignored for URL artwork (pre-tinted).
//
// Bare names (shadcn-internal glyphs like "check", "x",
// "chevron-down" passed by vendored components) have no URL:
// those fall back to a text glyph in the delegate `color`,
// which is what internal indicators want (check on primary,
// close X on popover, select chevron).
import QtQuick

Item {
    id: root

    property string name: ""
    property int size: 16
    property color color: "transparent"

    readonly property bool isUrl: name.indexOf("://") >= 0 || name.indexOf(".svg") >= 0
    // bakajiten-icons font glyphs (U+F101..U+F10B, generated in
    // build.rs from src/icons/*.svg; family registered by the
    // FontLoader in Main.qml).
    readonly property bool isIconFontGlyph: name.length === 1 && name.charCodeAt(0) >= 0xF101 && name.charCodeAt(0) <= 0xF10B
    readonly property string glyph: {
        switch (name) {
        case "check":
            return "✓"
        case "x":
            return "×"
        case "chevron-down":
            return "⌄"
        case "chevron-up":
            return "⌃"
        case "chevron-left":
            return "‹"
        case "chevron-right":
            return "›"
        case "minus":
            return "−"
        case "plus":
            return "+"
        case "arrow-down":
            return "↓"
        case "arrow-right":
            return "→"
        case "dot":
            return "•"
        case "ellipsis":
            return "…"
        default:
            return ""
        }
    }

    implicitWidth: size
    implicitHeight: size
    visible: name !== ""

    Text {
        anchors.centerIn: parent
        visible: root.isIconFontGlyph
        text: root.name
        color: root.color
        font.family: "bakajiten-icons"
        font.pixelSize: root.size
    }
    Image {
        anchors.fill: parent
        visible: root.isUrl
        source: root.isUrl ? root.name : ""
        sourceSize.width: root.size
        sourceSize.height: root.size
        fillMode: Image.PreserveAspectFit
        smooth: true
    }
    LucideGlyph {
        id: lucideGlyph
        anchors.fill: parent
        visible: !root.isUrl && !root.isIconFontGlyph && hasGlyph
        name: root.name
        size: root.size
        color: root.color
    }
    Text {
        anchors.centerIn: parent
        visible: !root.isUrl && !root.isIconFontGlyph && !lucideGlyph.hasGlyph && root.glyph !== ""
        text: root.glyph
        color: root.color
        font.pixelSize: root.size
    }
}
