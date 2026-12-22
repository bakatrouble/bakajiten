// Application theme, following the Audacity appshell design
// language (`src/app/configs/dark.cfg`, light.cfg; FlatButton /
// PageTabButton metrics, 1px stroke separators, spacing rhythm).
//
// Dark surfaces follow the flat #2C2C2C/#303030 pair (main/bars):
// `darkBackgroundPrimary` is the main background, and
// `darkBackgroundSecondary` is the bar surface (menubar, toolbar
// strips). Stroke and button inks stay the Audacity dark tokens
// verbatim; the accent is orange (not Audacity purple) in both
// themes. Light surfaces likewise. Further deliberate deviations:
// `borderWidth` stays 1 in dark (Audacity uses 0, but the results
// grid and text fields need the 1px definition the port promises)
// and `fontSecondaryColor` is a dimmed blue-gray (Audacity's token
// is near-white, meant for text on dark chips, unreadable as
// secondary text).
// `fontScale` carries the interface scale (25% steps) to every
// font in one place — including the search and candidate faces.
import QtQuick

QtObject {
    id: root

    property bool dark: true
    // Interface scale factor (1.0 = 100%).
    property real fontScale: 1.0

    // Surfaces: dark main is #2C2C2C, dark bars (menubar,
    // toolbar strips) are #303030.
    property color darkBackgroundPrimary: "#2C2C2C"
    property color darkBackgroundSecondary: "#303030"
    property color darkBackgroundTertiary: "#23272B"
    property color darkButtonColor: "#626A73"
    property color darkButtonHoverColor: "#6E767F"
    property color darkTextFieldColor: "#2F353B"
    property color darkPopupColor: "#2F353B"
    property color darkStrokeColor: "#444A4F"
    property color darkFontPrimary: "#F0F5FA"
    property color darkFontSecondary: "#B9C2CC"
    // Dimmed ink (Widgets QPalette::PlaceholderText parity, the
    // C++ dimmed() furigana/tag gray): pure grays, unlike the
    // blue-gray secondary ink above.
    property color darkFontDimmed: "#808080"
    property color darkLinkColor: "#8095FF"
    // Orange accent (white text stays readable on selections and
    // primary buttons in both themes; the light one runs darker
    // for contrast against the near-white surfaces).
    property color darkAccentColor: "#D97706"
    // Surfaces (Audacity light).
    property color lightBackgroundPrimary: "#F8F8F9"
    property color lightBackgroundSecondary: "#DFDFE3"
    property color lightBackgroundTertiary: "#EBEDF0"
    property color lightButtonColor: "#C2C4CF"
    property color lightButtonHoverColor: "#CFD2DA"
    property color lightTextFieldColor: "#F8F8F9"
    property color lightPopupColor: "#F8F8F9"
    property color lightStrokeColor: "#D4D5D9"
    property color lightFontPrimary: "#14151A"
    property color lightFontSecondary: "#5A5A5A"
    property color lightFontDimmed: "#767676"
    property color lightLinkColor: "#4060FF"
    property color lightAccentColor: "#B45309"

    property color whiteColor: "#FFFFFF"
    property color blackColor: "#000000"

    property color backgroundPrimary: dark ? darkBackgroundPrimary : lightBackgroundPrimary
    property color backgroundSecondary: dark ? darkBackgroundSecondary : lightBackgroundSecondary
    property color backgroundTertiary: dark ? darkBackgroundTertiary : lightBackgroundTertiary
    property color buttonColor: dark ? darkButtonColor : lightButtonColor
    property color buttonHoverColor: dark ? darkButtonHoverColor : lightButtonHoverColor
    property color textFieldColor: dark ? darkTextFieldColor : lightTextFieldColor
    property color popupColor: dark ? darkPopupColor : lightPopupColor
    property color strokeColor: dark ? darkStrokeColor : lightStrokeColor
    property color fontPrimaryColor: dark ? darkFontPrimary : lightFontPrimary
    property color fontSecondaryColor: dark ? darkFontSecondary : lightFontSecondary
    property color fontDimmedColor: dark ? darkFontDimmed : lightFontDimmed
    // Article badge fills (Widgets badgeGreen/badgeBlue parity:
    // accent green / link blue seeds at HSL lightness 0.35,
    // white text on top).
    property color badgeGreenColor: dark ? "#3A7A38" : "#308234"
    property color badgeBlueColor: dark ? "#0A47A8" : "#0000B2"
    property color linkColor: dark ? darkLinkColor : lightLinkColor
    property color accentColor: dark ? darkAccentColor : lightAccentColor

    // Metrics (Audacity FlatButton/PageTabButton rhythm).
    // Widget sizes are absolute (Widgets parity: 40px toolbar
    // buttons never scale); only fonts follow the interface scale.
    property real radius: 3
    property real borderWidth: 1
    property real toolbarHeight: 40
    property real iconSize: 20
    property real toolButtonBox: 40
    property real dialogButtonMinWidth: 132
    property real dialogButtonHeight: 36
    property real spacingSmall: 8
    property real spacingMedium: 16
    property real spacingLarge: 24

    // CJK face (OFL, see fonts/LICENSE-OFL.txt): embedded in the
    // QML bundle for release; debug/test builds load the sidecar
    // file instead (fontUrl set from Rust, empty = bundle path).
    // The Japanese-text fonts pin it explicitly so glyphs never
    // ride the system fallback chain (which resolves kana to the
    // KR face with line metrics that overflow small fields).
    property string fontUrl: ""
    property FontLoader cjkFont: FontLoader {
        source: root.fontUrl !== "" ? root.fontUrl
                                  : "qrc:/qt/qml/bakajiten/qml/fonts/NotoSansCJK-Regular.ttc"
    }

    // Fonts (scaled in one place). Japanese-text faces use px
    // sizes (DPI-independent); UI faces keep system point sizes.
    property font bodyFont: Qt.font({ pointSize: 10 * fontScale })
    property font bodyBoldFont: Qt.font({ pointSize: 10 * fontScale, bold: true })
    property font largeBodyFont: Qt.font({ pointSize: 12 * fontScale })
    property font largeBodyBoldFont: Qt.font({ pointSize: 12 * fontScale, bold: true })
    property font headingFont: Qt.font({ pointSize: 20 * fontScale, bold: true })
    property font searchFont: Qt.font({ family: cjkFont.name, pixelSize: 16 * fontScale })
    property font candidateFont: Qt.font({ family: cjkFont.name, pixelSize: 24 * fontScale })
    property font recognizerCandidateFont: Qt.font({ family: cjkFont.name, pixelSize: 20 * fontScale })
}
