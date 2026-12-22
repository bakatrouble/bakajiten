// Floating handwriting panel port (RecognizerWidget.ui +
// RecognizerWidgetChrome + PanelSize): plain child of the main
// window (no Qt::Window flag), anchored under the pen button. Drag
// the toolbar gaps to move it; drag the corner grip to resize with
// square-canvas snapping (grow-then-shrink); size persists. Soft
// drop shadow like the Widgets chrome.
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtQuick.Effects

Item {
    id: root
    // Root honors the content floor: a small persisted size at a
    // larger interface scale still fits canvas + toolbar box.
    width: Math.max(backend ? backend.panelWidth : 266, minBodyW()) + 16
    height: Math.max(backend ? backend.panelHeight : 300, minBodyH()) + 16
    visible: false

    property var backend
    property var dict
    property var shaper
    property var theme
    property var hover
    property alias strip: candidatesList
    signal accepted(string text)

    // Forward to the window-level KanjiHover controller.
    HoverHandler {
        id: panelHover
        onPointChanged: {
            if (root.hover)
                root.hover.resolve(root.mapToGlobal(point.position.x, point.position.y))
        }
        onHoveredChanged: {
            if (!hovered && root.hover)
                root.hover.leftWindow()
        }
    }

    function ink() {
        return theme.fontPrimaryColor.toString()
    }

    function toggleUnder(pos) {
        if (visible) {
            visible = false
            return
        }
        var p = root.parent.mapFromGlobal(pos.x, pos.y)
        x = Math.max(0, p.x - 8)
        y = Math.max(0, p.y - 8)
        visible = true
    }

    // Free resize (no shape forcing): the canvas takes the
    // slack. Minimums are the scale-aware content floor (canvas +
    // toolbar box / strip + status + shadow).
    function clampSize(w, h, minW, minH, maxW, maxH) {
        return [Math.min(Math.max(w, minW), maxW), Math.min(Math.max(h, minH), maxH)]
    }
    // Minimum body size: canvas floor + one toolbar box wide,
    // canvas floor + strip + status row tall, plus the inner
    // padding, column gaps and 1px separators. The resize grip
    // and the root binding clamp to this so the contents never
    // spill outside the panel at minimum size.
    function minBodyW() {
        // 8px inner padding on each side.
        return 200 + (theme ? theme.toolButtonBox : 40) + 16
    }
    function minBodyH() {
        // 8px inner padding top/bottom (16) + four 8px column gaps
        // (32) + two 1px separators.
        return 200 + 44 + 18 + 16 + 32 + 2
    }

    MultiEffect {
        anchors.fill: panelBody
        source: panelBody
        shadowEnabled: true
        shadowColor: Qt.rgba(0, 0, 0, 0.55)
        shadowBlur: 0.8
        shadowHorizontalOffset: 2
        shadowVerticalOffset: 3
    }

    Rectangle {
        id: panelBody
        x: 8
        y: 8
        width: parent.width - 16
        height: parent.height - 16
        // Clip: at minimum size the contents truncate inside the
        // chrome instead of painting over the window.
        clip: true
        color: theme.backgroundPrimary
        border.width: theme.borderWidth
        border.color: theme.strokeColor
        radius: theme.radius

        ColumnLayout {
            // Breeze-like inner padding: 8px around the content,
            // 8px between the blocks, 1px stroke separators between
            // the canvas row, the strip and the status row.
            anchors.fill: parent
            anchors.margins: 8
            spacing: 8

            RowLayout {
                Layout.fillWidth: true
                Layout.fillHeight: true
                spacing: 0

                // Sunken 1px frame around the canvas (Breeze box):
                // the ink area keeps its own geometry, so pen-space
                // mapping is unchanged (submit still reads the live
                // canvas size).
                Rectangle {
                    id: canvasFrame
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    Layout.minimumWidth: 200
                    Layout.minimumHeight: 200
                    color: "transparent"
                    border.width: theme.borderWidth
                    border.color: theme.strokeColor
                    radius: theme.radius
                    clip: true

                    HandwritingCanvas {
                        id: canvas
                        anchors.fill: parent
                        anchors.margins: 1
                        gridEnabled: root.backend ? root.backend.gridEnabled : true
                        onStrokeFinished: strokes => root.backend.recognize(strokes, canvas.width, canvas.height)
                        // Right-click clears the backend too (undo/redo
                        // stacks), not just the visible ink.
                        onCleared: if (root.backend) root.backend.clear()
                    }
                }

                ColumnLayout {
                    id: toolbarCol
                    spacing: 0
                    // Pinned to exactly one toolbar box: the panel
                    // width is canvas + this column, no gap/overhang.
                    Layout.fillHeight: true
                    Layout.preferredWidth: theme.toolButtonBox
                    Layout.minimumWidth: theme.toolButtonBox
                    Layout.maximumWidth: theme.toolButtonBox
                    MButton {
                        theme: root.theme
                        flat: true
                        iconSource: root.shaper.icon("close", root.ink())
                        ToolTip.text: "Close"
                        ToolTip.visible: hovered
                        Layout.preferredWidth: theme.toolButtonBox
                        Layout.preferredHeight: theme.toolButtonBox
                        Layout.minimumWidth: theme.toolButtonBox
                        Layout.minimumHeight: theme.toolButtonBox
                        minWidth: theme.toolButtonBox
                        buttonHeight: theme.toolButtonBox
                        onClicked: root.visible = false
                    }
                    MButton {
                        theme: root.theme
                        flat: true
                        iconSource: root.shaper.icon("grid", root.ink())
                        checkable: true
                        checked: true
                        ToolTip.text: "Grid"
                        ToolTip.visible: hovered
                        Layout.preferredWidth: theme.toolButtonBox
                        Layout.preferredHeight: theme.toolButtonBox
                        Layout.minimumWidth: theme.toolButtonBox
                        Layout.minimumHeight: theme.toolButtonBox
                        minWidth: theme.toolButtonBox
                        buttonHeight: theme.toolButtonBox
                        onToggled: if (root.backend) root.backend.gridEnabled = checked
                    }
                    Item { Layout.fillHeight: true }
                    // Toolbar gaps double as a drag handle.
                    MouseArea {
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        Layout.minimumHeight: 0
                        cursorShape: Qt.SizeAllCursor
                        property point lastPos
                        onPressed: mouse => lastPos = {x: mouse.x, y: mouse.y}
                        onPositionChanged: mouse => {
                            if (pressed) {
                                var p = mapToItem(root.parent, mouse.x, mouse.y)
                                var o = mapToItem(root.parent, lastPos.x, lastPos.y)
                                root.x += p.x - o.x
                                root.y += p.y - o.y
                            }
                        }
                    }
                    MButton {
                        theme: root.theme
                        flat: true
                        iconSource: root.shaper.icon("undo", root.ink())
                        ToolTip.text: "Undo"
                        ToolTip.visible: hovered
                        Layout.preferredWidth: theme.toolButtonBox
                        Layout.preferredHeight: theme.toolButtonBox
                        Layout.minimumWidth: theme.toolButtonBox
                        Layout.minimumHeight: theme.toolButtonBox
                        minWidth: theme.toolButtonBox
                        buttonHeight: theme.toolButtonBox
                        onClicked: canvas.setStrokes(root.backend.undo())
                    }
                    MButton {
                        theme: root.theme
                        flat: true
                        iconSource: root.shaper.icon("redo", root.ink())
                        ToolTip.text: "Redo"
                        ToolTip.visible: hovered
                        Layout.preferredWidth: theme.toolButtonBox
                        Layout.preferredHeight: theme.toolButtonBox
                        Layout.minimumWidth: theme.toolButtonBox
                        Layout.minimumHeight: theme.toolButtonBox
                        minWidth: theme.toolButtonBox
                        buttonHeight: theme.toolButtonBox
                        onClicked: canvas.setStrokes(root.backend.redo())
                    }
                    MButton {
                        theme: root.theme
                        flat: true
                        iconSource: root.shaper.icon("erase", root.ink())
                        ToolTip.text: "Clear"
                        ToolTip.visible: hovered
                        Layout.preferredWidth: theme.toolButtonBox
                        Layout.preferredHeight: theme.toolButtonBox
                        Layout.minimumWidth: theme.toolButtonBox
                        Layout.minimumHeight: theme.toolButtonBox
                        minWidth: theme.toolButtonBox
                        buttonHeight: theme.toolButtonBox
                        onClicked: { root.backend.clear(); canvas.clear() }
                    }
                }
            }

            Rectangle {
                Layout.fillWidth: true
                Layout.preferredHeight: 1
                color: theme.strokeColor
            }

            RecognizerStrip {
                id: candidatesList
                Layout.fillWidth: true
                Layout.preferredHeight: 44
                Layout.minimumHeight: 44
                Layout.minimumWidth: 44
                theme: root.theme
                model: root.backend
                onAccepted: text => root.accepted(text)
                onPressed: if (root.hover) root.hover.hideNow()
                onContentMoved: if (root.hover) root.hover.hideNow()
            }

            Rectangle {
                Layout.fillWidth: true
                Layout.preferredHeight: 1
                color: theme.strokeColor
            }

            RowLayout {
                Layout.fillWidth: true
                Layout.minimumWidth: 0
                Label {
                    Layout.fillWidth: true
                    Layout.minimumWidth: 40
                    font: theme.bodyFont
                    color: theme.fontSecondaryColor
                    elide: Text.ElideRight
                    text: root.backend ? root.backend.statusText : ""
                }
                // First use fetches Google's Japanese pack (15 MB)
                // over the network — nothing downloads without a tap.
                MButton {
                    theme: root.theme
                    flat: true
                    text: "Download"
                    visible: root.backend ? !root.backend.modelReady : false
                    minWidth: 96
                    buttonHeight: 30
                    ToolTip.text: "Fetch the handwriting model (15 MB)"
                    ToolTip.visible: hovered
                    onClicked: if (root.backend) root.backend.download_model()
                }
                // Resize grip (free-resize parity).
                MouseArea {
                    id: resizeGrip
                    Layout.preferredWidth: 18
                    Layout.preferredHeight: 18
                    cursorShape: Qt.SizeFDiagCursor
                    ToolTip.text: "Drag to resize"
                    ToolTip.visible: containsMouse
                    hoverEnabled: true
                    Label {
                        anchors.centerIn: parent
                        text: "◢"
                        font.pixelSize: 12
                        color: theme.fontSecondaryColor
                    }
                    property int startW: 0
                    property int startH: 0
                    property real startGX: 0
                    property real startGY: 0
                    onPressed: mouse => {
                        var g = mapToGlobal(mouse.x, mouse.y)
                        startGX = g.x
                        startGY = g.y
                        startW = root.width
                        startH = root.height
                    }
                    onPositionChanged: mouse => {
                        if (!pressed)
                            return
                        var maxW = root.parent ? root.parent.width - root.x : 1200
                        var maxH = root.parent ? root.parent.height - root.y : 1200
                        // Global deltas: the grip itself moves as the
                        // panel grows, so grip-local deltas would
                        // shrink mid-drag and oscillate. Minimums are
                        // the scale-aware content floor (canvas +
                        // toolbar box / half strip + status + shadow).
                        var g = mapToGlobal(mouse.x, mouse.y)
                        var minW = Math.ceil(root.minBodyW() + 16)
                        var minH = Math.ceil(root.minBodyH() + 16)
                        var s = root.clampSize(startW + (g.x - startGX), startH + (g.y - startGY), minW, minH, Math.max(minW, maxW), Math.max(minH, maxH))
                        root.width = s[0]
                        root.height = s[1]
                    }
                    onReleased: {
                        if (root.backend)
                            root.backend.save_panel_size(Math.round(root.width - 16), Math.round(root.height - 16))
                    }
                }
            }
        }
    }
}
