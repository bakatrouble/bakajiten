// Article badges row (extracted from ArticlePane,
// ArticleView parity): common-word green + JLPT blue fills,
// white text, 2px/6px padding, one row, 6px apart. `host` is
// the ArticlePane root; `theme` mirrors the host theme.
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

RowLayout {
    property var host
    property var theme

    visible: host.article !== null && (host.article.common === true || host.article.jlpt > 0)
    Layout.fillWidth: true
    spacing: 6

    Rectangle {
        visible: host.article !== null && host.article.common === true
        Layout.preferredWidth: commonLabel.implicitWidth + 12
        Layout.preferredHeight: commonLabel.implicitHeight + 4
        color: theme ? theme.badgeGreenColor : "transparent"
        Label {
            id: commonLabel
            anchors.centerIn: parent
            text: "Common word"
            font: theme ? theme.bodyFont : undefined
            color: theme ? theme.whiteColor : undefined
        }
    }
    Rectangle {
        visible: host.article !== null && host.article.jlpt > 0
        Layout.preferredWidth: jlptLabel.implicitWidth + 12
        Layout.preferredHeight: jlptLabel.implicitHeight + 4
        color: theme ? theme.badgeBlueColor : "transparent"
        Label {
            id: jlptLabel
            anchors.centerIn: parent
            text: host.article ? ("JLPT N" + (6 - host.article.jlpt)) : ""
            font: theme ? theme.bodyFont : undefined
            color: theme ? theme.whiteColor : undefined
        }
    }
    Item { Layout.fillWidth: true }
}
