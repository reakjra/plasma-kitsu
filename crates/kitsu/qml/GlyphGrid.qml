pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import QtQuick.Templates as T
import org.kde.kirigami as Kirigami

GridView {
    id: root

    required property bool listLayout
    required property int glyphSize
    required property T.ScrollBar scrollBar
    readonly property int cellSize: root.glyphSize * 2
    readonly property int columns: root.listLayout ? 1 : Math.max(1, Math.floor(width / root.cellSize))

    signal chosen(glyph: string)
    signal dismissed
    signal topEdgeReached
    signal erased
    signal typed(text: string)

    clip: true
    boundsBehavior: Flickable.StopAtBounds
    cellWidth: Math.floor(width / root.columns)
    cellHeight: root.cellSize
    leftMargin: Math.floor((width - root.columns * cellWidth) / 2)

    QQC2.ScrollBar.vertical: root.scrollBar

    Kirigami.WheelHandler {
        target: root
    }

    Keys.onEscapePressed: root.dismissed()
    Keys.onPressed: event => {
        switch (event.key) {
        case Qt.Key_Return:
        case Qt.Key_Enter:
            if (root.currentItem)
                root.chosen(root.currentItem.glyph);
            event.accepted = true;
            break;
        case Qt.Key_Up:
            if (root.currentIndex < root.columns) {
                root.topEdgeReached();
                event.accepted = true;
            }
            break;
        case Qt.Key_Backspace:
            root.erased();
            event.accepted = true;
            break;
        default:
            if (/^[^\x00-\x1f\x7f]+$/.test(event.text)) {
                root.typed(event.text);
                event.accepted = true;
            }
        }
    }

    delegate: QQC2.ItemDelegate {
        id: cell

        required property int index
        required property string glyph
        required property string label

        width: root.cellWidth
        height: root.cellHeight
        focusPolicy: Qt.NoFocus
        highlighted: cell.GridView.isCurrentItem
        onClicked: root.chosen(cell.glyph)

        Accessible.name: cell.label

        QQC2.ToolTip.text: cell.label
        QQC2.ToolTip.visible: cell.hovered && !root.listLayout && cell.label !== ""
        QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay

        contentItem: RowLayout {
            spacing: Kirigami.Units.largeSpacing

            QQC2.Label {
                Layout.fillWidth: !root.listLayout
                Layout.maximumWidth: root.listLayout ? cell.width / 2 : -1
                horizontalAlignment: root.listLayout ? Text.AlignLeft : Text.AlignHCenter
                text: cell.glyph
                textFormat: Text.PlainText
                elide: Text.ElideRight
                fontSizeMode: Text.HorizontalFit
                minimumPixelSize: Math.round(root.glyphSize / 2)
                font.pixelSize: root.glyphSize
            }

            QQC2.Label {
                Layout.fillWidth: true
                visible: root.listLayout
                horizontalAlignment: Text.AlignRight
                text: cell.label
                textFormat: Text.PlainText
                elide: Text.ElideRight
                opacity: 0.7
            }
        }
    }
}
