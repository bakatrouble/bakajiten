// bakajiten addition (see VENDORING.md): pure-QML Lucide icon
// rendering — the upstream LucideIcons module needs a native
// IconFont C++ type, so instead the vendored Lucide font is
// loaded with FontLoader and glyphs are drawn as Text from
// the upstream codepoint table (assets/lucide_codepoints.js).
// Contract mirrors SvgIcon: name/size/color.
import QtQuick
import "assets/lucide_codepoints.js" as Codepoints

Item {
    id: root

    property string name: ""
    property int size: 16
    property color color: "transparent"

    readonly property string glyph: Codepoints.glyph(name)
    readonly property bool hasGlyph: Codepoints.hasGlyph(name)

    implicitWidth: size
    implicitHeight: size
    visible: hasGlyph

    FontLoader {
        id: lucideFont
        source: Qt.resolvedUrl("assets/lucide.ttf")
    }

    Text {
        anchors.centerIn: parent
        visible: root.hasGlyph
        text: root.glyph
        color: root.color
        font.family: lucideFont.name
        font.pixelSize: root.size
        horizontalAlignment: Text.AlignHCenter
        verticalAlignment: Text.AlignVCenter
    }
}
