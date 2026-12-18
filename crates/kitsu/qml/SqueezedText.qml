import QtQuick
import QtQuick.Controls as QQC2

Item {
    id: root

    property alias text: label.text
    property alias color: label.color
    property real maximumPixelSize: 100
    readonly property bool sideways: (metrics.width > metrics.height) !== (root.width > root.height)

    function fit(): void {
        let lower = 1;
        let upper = root.maximumPixelSize;
        while (upper - lower > 0.1) {
            const middle = (lower + upper) / 2;
            label.font.pixelSize = middle;
            if (label.contentHeight > label.height || label.contentWidth > label.width)
                upper = middle;
            else
                lower = middle;
        }
        label.font.pixelSize = lower;
    }

    Component.onCompleted: root.fit()

    TextMetrics {
        id: metrics
        text: root.text
    }

    QQC2.Label {
        id: label
        anchors.centerIn: parent
        width: root.sideways ? root.height : root.width
        height: root.sideways ? root.width : root.height
        rotation: root.sideways ? 90 : 0
        verticalAlignment: Text.AlignVCenter
        textFormat: Text.PlainText
        renderType: Text.QtRendering
        wrapMode: Text.Wrap
    }
}
