import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Effects
import org.kde.kirigami as Kirigami
import kitsu

Item {
    id: root

    required property Image screenshot
    required property point pixel
    required property real zoom
    required property color picked
    required property string text

    readonly property int cells: 2 * Math.round((root.width / root.zoom - 1) / 2) + 1
    readonly property real cellSize: root.width / root.cells
    readonly property real pixelSize: root.screenshot.width / Math.max(1, root.screenshot.implicitWidth)
    readonly property color outline: Kirigami.ColorUtils.brightnessForColor(root.picked) === Kirigami.ColorUtils.Light ? "black" : "white"

    height: root.width

    Rectangle {
        anchors.fill: parent
        color: "black"
        layer.enabled: true
        layer.effect: MultiEffect {
            autoPaddingEnabled: false
            maskEnabled: true
            maskSource: circle
            maskThresholdMin: 0.5
            maskSpreadAtMin: 1
        }

        ShaderEffectSource {
            anchors.fill: parent
            smooth: false
            sourceItem: root.screenshot
            sourceRect: Qt.rect((root.pixel.x - (root.cells - 1) / 2) * root.pixelSize, (root.pixel.y - (root.cells - 1) / 2) * root.pixelSize, root.cells * root.pixelSize, root.cells * root.pixelSize)
            textureSize: Qt.size(root.cells, root.cells)
        }
    }

    Rectangle {
        id: circle
        anchors.fill: parent
        radius: root.width / 2
        layer.enabled: true
        visible: false
    }

    Rectangle {
        anchors.fill: parent
        radius: root.width / 2
        color: "transparent"
        border.width: Kirigami.Units.largeSpacing
        border.color: root.picked
    }

    Rectangle {
        anchors.fill: parent
        anchors.margins: -border.width
        radius: width / 2
        color: "transparent"
        border.width: 1
        border.color: root.outline
    }

    Rectangle {
        anchors.centerIn: parent
        width: root.cellSize + 2 * border.width
        height: width
        color: "transparent"
        border.width: 1
        border.color: root.outline
    }

    FloatingPanel {
        readonly property real gap: Kirigami.Units.largeSpacing
        readonly property bool fitsBelow: root.y + root.height + gap + height <= root.parent.height
        readonly property real centered: root.x + (root.width - width) / 2

        x: Math.max(gap, Math.min(centered, root.parent.width - width - gap)) - root.x
        y: fitsBelow ? root.height + gap : -height - gap
        width: label.implicitWidth + 2 * Kirigami.Units.largeSpacing
        height: label.implicitHeight + 2 * Kirigami.Units.smallSpacing

        QQC2.Label {
            id: label
            anchors.centerIn: parent
            text: root.text
            textFormat: Text.PlainText
        }
    }
}
