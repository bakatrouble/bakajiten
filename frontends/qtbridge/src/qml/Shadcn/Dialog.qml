import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC

/*!
    \qmltype Dialog
    \inqmlmodule Shadcn
    \inherits QtQuick.Window
    \brief A modal dialog with a header, body and an optional footer bar.

    Dialog wraps a top-level \c Window with the shadcn (base-mira) look:
    a popover surface, a header holding the title, optional \l description
    and a close button, a body filled by the default content, and an
    optional footer bar separated by a divider and tinted with a muted
    background.

    bakajiten rewrite (see VENDORING.md): the vendored component was a
    QtQuick.Controls \c Dialog (a \c Popup). Popup has no minimum-size
    API, so Popup.Window dialogs could be collapsed below their content
    by a manual resize. This rewrite roots the component in \c Window
    instead (real \c minimumWidth/\c minimumHeight, WM-enforced) while
    keeping the Popup-era API the app uses: \l modal maps to
    \c Qt.WindowModal, \l popupType and \l closePolicy are accepted and
    ignored, and the dialog centers on its \l transientParent (the
    enclosing ApplicationWindow by default) whenever it shows or
    the UI scale changes, replacing the old \c anchors.centerIn.
    There is no modal
    scrim: WindowModal blocks input without dimming.

    \qml
    Dialog {
        title: "Are you sure?"
        description: "This action cannot be undone."
        Text { text: "Body content goes here." }
        footerContent: RowLayout {
            Item { Layout.fillWidth: true }
            Button { text: "Cancel" }
            Button { text: "Confirm" }
        }
    }
    \endqml
*/
Window {
    id: control

    /*!
        \qmlproperty string Dialog::description
        Optional muted sub-title shown under the title in the header.
    */
    property string description: ""

    /*!
        \qmlproperty bool Dialog::showCloseButton
        Whether to show the top-right close button (the web XIcon). Defaults to \c true.
    */
    property bool showCloseButton: true

    // bakajiten patch (see VENDORING.md): set false for
    // top-level window dialogs, where the window manager's
    // title bar already shows the title and close button.
    property bool showHeader: true

    /*!
        \qmlproperty bool Dialog::clipContent
        Whether the body clips its content. Defaults to \c true, which keeps overflowing
        content inside the content area instead of bleeding under the
        footer or past the corners.

        Set to \c false when the body deliberately hosts something that must escape those
        bounds — a suggestion panel anchored to an input, for example, which is visually
        part of the input rather than of the body flow. Turning it off also raises the
        content above the footer in the stacking order: overflow that renders behind the
        footer would be pointless.
    */
    property bool clipContent: true

    // bakajiten patch (see VENDORING.md): per-dialog corner
    // radius override; -1 (default) uses Theme.radiusXl.
    property real cornerRadius: -1
    readonly property real _cornerRadius: cornerRadius >= 0 ? cornerRadius : Theme.radiusXl

    /*!
        \qmlproperty list<QtObject> Dialog::footerContent
        Footer content slot, typically a single \c RowLayout of buttons. The
        component lays it out inside the padded, muted, divider-topped footer bar
        and stretches it to full width so trailing alignment works.
    */
    property alias footerContent: footerHost.data

    // Popup-era API compatibility (see header note): modal maps to
    // WindowModal; popupType/closePolicy are accepted and ignored.
    property bool modal: true
    property int popupType: QQC.Popup.Window
    property int closePolicy: 0

    // Body padding (p-4 in the vendored original, where the base
    // Dialog applied it to the contentItem).
    property real padding: Theme.space4

    // Surface fill; bakajiten patch: dialogs may override it (the
    // kanji dialog paints the window background instead of popover).
    property color surfaceColor: Theme.popover

    // Default content lands in the padded body host.
    default property alias contentData: bodyItem.data

    color: "transparent"
    transientParent: QQC.ApplicationWindow.window
    modality: modal ? Qt.WindowModal : Qt.NonModal

    function open() {
        visible = true
    }

    function centerOnParent() {
        if (transientParent) {
            x = transientParent.x + Math.round((transientParent.width - width) / 2)
            y = transientParent.y + Math.round((transientParent.height - height) / 2)
        }
    }

    // Replaces the old anchors.centerIn: center on show and when
    // the UI scale changes (which resizes the dialog via its width/
    // height bindings), but deliberately not on WM resize drags —
    // repositioning on every resize tick fights the drag and makes
    // resizing feel laggy.
    onVisibleChanged: {
        if (visible)
            centerOnParent()
    }
    Connections {
        target: Theme
        function onUiScaleChanged() {
            if (control.visible)
                control.centerOnParent()
        }
    }

    // Content surface: popover base + ring-1 ring-foreground/10 + rounded-xl.
    // bakajiten patches: the fill is surfaceColor, there is no shadow
    // layer (its padding area was left transparent at the window's
    // bottom edge; toplevel windows get the compositor's shadow), and
    // the fill bleeds into the QPA window-decoration margins (10px+
    // on Wayland) so no transparent frame shows between chrome and
    // surface.
    Rectangle {
        anchors.fill: parent
        color: control.surfaceColor
        radius: control._cornerRadius
        Rectangle {
            anchors.fill: parent
            anchors.margins: -64
            color: parent.color
            z: -1
        }
        border.width: Theme.overlayRingWidth
        border.color: Theme.overlayRing
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: 0

        // Header: title + description + close button. The header sits
        // outside the body padding, so it carries its own space4 insets.
        Item {
            Layout.fillWidth: true
            visible: control.showHeader && (control.title !== "" || control.description !== "" || control.showCloseButton)
            Layout.preferredHeight: visible
                ? Math.max(headerCol.implicitHeight, control.showCloseButton ? 24 : 0) + Theme.space4
                : 0

            ColumnLayout {
                id: headerCol
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.top: parent.top
                anchors.leftMargin: Theme.space4
                anchors.rightMargin: control.showCloseButton ? Theme.space4 + 24 : Theme.space4
                anchors.topMargin: Theme.space4
                spacing: Theme.space1        // gap-1

                Text {
                    visible: control.title !== ""
                    text: control.title
                    color: Theme.foreground
                    font.pixelSize: Theme.textSm     // text-sm = 14
                    font.weight: Font.Medium
                    wrapMode: Text.Wrap
                    Layout.fillWidth: true
                }
                Text {
                    visible: control.description !== ""
                    text: control.description
                    color: Theme.mutedForeground
                    font.pixelSize: Theme.textXs
                    wrapMode: Text.Wrap
                    Layout.fillWidth: true
                }
            }

            IconButton {
                id: closeBtn
                visible: control.showCloseButton
                anchors.top: parent.top
                anchors.right: parent.right
                anchors.topMargin: Theme.space2
                anchors.rightMargin: Theme.space2
                iconName: "x"
                variant: IconButton.Ghost
                size: IconButton.Small
                onClicked: control.close()
            }
        }

        // Body: default content, padded by `padding` and clipped
        // unless clipContent is false (then it stacks above the footer).
        Item {
            Layout.fillWidth: true
            Layout.fillHeight: true

            Item {
                id: bodyItem
                anchors.fill: parent
                anchors.margins: control.padding
                clip: control.clipContent
                z: control.clipContent ? 0 : 1
            }
        }

        // Footer bar: a single muted fill that sits flush inside the dialog border so
        // the border reads as one piece; only a divider separates it from the body. The
        // fill is inset by the border width and its bottom corners match the interior
        // curve (radiusXl - border) so there is no visible seam. Content is padded (p-4)
        // and stretched to full width so a trailing RowLayout right-aligns its buttons.
        Item {
            id: footer
            Layout.fillWidth: true
            visible: footerHost.children.length > 0
            Layout.preferredHeight: visible ? footerHost.childrenRect.height + 2 * Theme.space4 : 0

            // Muted fill, inset inside the border, bottom corners hugging the interior.
            Rectangle {
                anchors.fill: parent
                anchors.leftMargin: Theme.overlayRingWidth
                anchors.rightMargin: Theme.overlayRingWidth
                anchors.bottomMargin: Theme.overlayRingWidth
                color: Theme.alpha(Theme.muted, 0.5)      // bg-muted/50
                topLeftRadius: 0
                topRightRadius: 0
                // Never negative: the inset is subtracted so the fill hugs the interior of the
                // ring, and a theme with square corners would otherwise ask for -1.
                bottomLeftRadius: Math.max(0, control._cornerRadius - Theme.overlayRingWidth)
                bottomRightRadius: Math.max(0, control._cornerRadius - Theme.overlayRingWidth)
            }
            // Divider between body and footer (border-t only — no surrounding border).
            Rectangle {
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.top: parent.top
                anchors.leftMargin: Theme.overlayRingWidth
                anchors.rightMargin: Theme.overlayRingWidth
                height: 1
                color: Theme.border
            }

            Item {
                id: footerHost
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.verticalCenter: parent.verticalCenter
                anchors.leftMargin: Theme.space4
                anchors.rightMargin: Theme.space4
                implicitHeight: childrenRect.height
            }
            Binding {
                target: footerHost.children.length > 0 ? footerHost.children[0] : null
                property: "width"
                value: footerHost.width
            }
        }
    }

    // bakajiten patch: enter/exit zoom transitions removed —
    // dialogs appear/disappear instantly (per-instance empty
    // Transitions still left a close delay).
}
