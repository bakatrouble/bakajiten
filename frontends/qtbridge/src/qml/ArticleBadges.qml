// Article badges row (extracted from ArticlePane,
// ArticleView parity): common-word + JLPT badges as
// Sh.Badge pills (Default for Common; JLPT keeps the
// Widgets blue fill via bgColor override), one row,
// 6px apart. `host` is the ArticlePane root.
import QtQuick
import QtQuick.Layouts
import Shadcn as Sh

RowLayout {
    property var host

    visible: host.article !== null && (host.article.common === true || host.article.jlpt > 0)
    Layout.fillWidth: true
    spacing: 6

    Sh.Badge {
        visible: host.article !== null && host.article.common === true
        text: "Common word"
        variant: Sh.Badge.Default
    }
    Sh.Badge {
        visible: host.article !== null && host.article.jlpt > 0
        text: host.article ? ("JLPT N" + (6 - host.article.jlpt)) : ""
        variant: Sh.Badge.Secondary
        bgColor: Sh.Theme.dark ? "#0A47A8" : "#0000B2"
        fgColor: "white"
    }
    Item {
        Layout.fillWidth: true
    }
}
