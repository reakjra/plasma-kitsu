import QtQuick
import QtQuick.Templates as T
import org.kde.kirigami as Kirigami

T.ScrollBar {
    id: root

    implicitWidth: Kirigami.Units.largeSpacing
    orientation: Qt.Vertical
    visible: root.size < 1
    minimumSize: 0.1
    padding: Math.round((root.width - Kirigami.Units.smallSpacing) / 2)
    verticalPadding: 0

    contentItem: Rectangle {
        radius: width / 2
        color: Kirigami.Theme.textColor
        opacity: root.pressed ? 0.6 : root.hovered ? 0.45 : 0.25

        Behavior on opacity {
            NumberAnimation {
                duration: Kirigami.Units.shortDuration
            }
        }
    }
}
