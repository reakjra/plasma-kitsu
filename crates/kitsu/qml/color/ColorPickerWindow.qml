import QtQuick
import kitsu

FadingWindow {
    id: root

    required property ScreenColors colors
    required property var options

    signal picked(text: string)

    onFadedOut: root.colors.dismiss()

    Item {
        anchors.fill: parent
        opacity: root.presence

        Image {
            id: frozenScreen
            anchors.fill: parent
            cache: false
            smooth: false
            source: root.colors.image
        }

        MouseArea {
            id: pointer

            function pixelAt(position: real, length: real, pixels: int): int {
                return Math.max(0, Math.min(Math.floor(position / length * pixels), pixels - 1));
            }

            anchors.fill: parent
            hoverEnabled: true
            cursorShape: Qt.BlankCursor
            onClicked: {
                root.picked(lens.text);
                root.fadeOut();
            }
        }

        ColorLens {
            id: lens
            x: pointer.mouseX - width / 2
            y: pointer.mouseY - height / 2
            width: root.options.lens_size
            visible: pointer.containsMouse
            screenshot: frozenScreen
            zoom: root.options.zoom
            pixel: Qt.point(pointer.pixelAt(pointer.mouseX, pointer.width, frozenScreen.implicitWidth), pointer.pixelAt(pointer.mouseY, pointer.height, frozenScreen.implicitHeight))
            picked: root.colors.hexAt(pixel.x, pixel.y)
            text: root.colors.textAt(pixel.x, pixel.y)
        }
    }
}
