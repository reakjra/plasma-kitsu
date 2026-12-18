import QtQuick
import kitsu

Item {
    id: root

    required property string code

    CrosshairCode {
        id: parser
    }

    Item {
        x: Math.floor(root.width / 2)
        y: Math.floor(root.height / 2)

        Repeater {
            model: JSON.parse(parser.shapes(root.code))

            Rectangle {
                required property var modelData
                x: modelData.x
                y: modelData.y
                width: modelData.width
                height: modelData.height
                antialiasing: false
                color: Qt.alpha(modelData.color, modelData.opacity)
                border.width: modelData.outline
                border.color: Qt.alpha("black", modelData.outline_opacity)
            }
        }
    }
}
