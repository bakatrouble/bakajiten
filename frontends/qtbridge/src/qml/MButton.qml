// Pushbutton in the stock QtWidgets/Breeze dark language: solid
// fill, visible 1px stroke outline, radius 3, 12px horizontal
// padding each side; hover/pressed/disabled fills stay distinct,
// optional centered icon, min widths (132 text / 24 narrow).
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Button {
    id: root

    property string iconName: ""
    // Ink `#rrggbb` for the `currentColor` SVG artwork.
    property string iconInk: "#EBEBEB"
    property var iconSource: null
    property bool primary: false
    property real minWidth: 132
    property real buttonHeight: 36
    // Icon render size (px): 30 at 100%, matching the Widgets
    // `ButtonIcon::sidePx` (30px glyph in the 40px box). Driven off
    // the scaled icon metric so padding stays proportional.
    property real iconSize: theme && theme.iconSize ? theme.iconSize * 1.5 : 30
    property font labelFont: theme.bodyFont
    property color tintColor: "transparent"

    // Breeze horizontal rhythm: 12px of padding on each side of
    // the content (icon + 8px gap + label).
    // Text buttons reserve the 12px rhythm each side; icon-only
    // buttons size to the glyph, so square 40px boxes stay square
    // (an inflated minimum would stretch and off-center them).
    implicitWidth: Math.max(minWidth, contentRow.implicitWidth + (root.text !== "" ? 24 : 0))
    implicitHeight: buttonHeight

    focusPolicy: Qt.StrongFocus
    // Zero style padding: implicitWidth already reserves the 12px
    // text rhythm, and style padding would squeeze the content row
    // narrower than the 30px icon (pushing it off-center).
    leftPadding: 0
    rightPadding: 0
    topPadding: 0
    bottomPadding: 0

    background: Rectangle {
        radius: theme.radius
        // Flat buttons (search bar): no face or border at rest,
        // border only on hover, border + accent face when checked.
        // Raised buttons (dialogs) keep the Breeze face always.
        border.width: root.flat
            ? ((root.hovered || root.checked || root.down || root.pressed || root.primary) ? theme.borderWidth : 0)
            : theme.borderWidth
        border.color: theme.strokeColor
        color: {
            if (!root.enabled)
                return root.flat ? "transparent" : theme.buttonColor
            if (root.checked || root.down || root.pressed || root.primary)
                return theme.accentColor
            if (root.hovered)
                return root.flat ? "transparent" : theme.buttonHoverColor
            return root.flat ? "transparent" : theme.buttonColor
        }
        opacity: root.enabled ? 1.0 : 0.4
        Rectangle {
            anchors.fill: parent
            radius: parent.radius
            color: root.tintColor
            visible: root.tintColor.a > 0
        }
    }

    // Centered group (icon + label): a full-width RowLayout does
    // not reliably center a lone icon (invisible label/spacing
    // skew it left), so the row sizes to its children and centers
    // as a block.
    contentItem: Item {
        RowLayout {
            id: contentRow
            anchors.centerIn: parent
            spacing: 8
            // Disabled greys the label/icon along with the dimmed face
            // (Breeze drops the whole button, not just the fill).
            opacity: root.enabled ? 1.0 : 0.5
            Image {
                visible: root.iconName !== "" || root.iconSource !== null
                source: root.iconSource !== null ? root.iconSource : (root.iconName !== "" ? root.iconName : "")
                sourceSize.width: root.iconSize
                sourceSize.height: root.iconSize
                Layout.preferredWidth: root.iconSize
                Layout.preferredHeight: root.iconSize
                Layout.alignment: Qt.AlignVCenter
            }
            Label {
                visible: root.text !== ""
                text: root.text
                font: root.labelFont
                color: (root.primary || root.down || root.pressed || root.checked) && root.enabled ? theme.whiteColor : theme.fontPrimaryColor
                Layout.alignment: Qt.AlignVCenter
                horizontalAlignment: Text.AlignHCenter
                elide: Text.ElideRight
            }
        }
    }

    property var theme
}
