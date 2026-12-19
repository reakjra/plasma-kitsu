import QtQuick
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

QQC2.AbstractButton {
    id: root

    property bool current: false

    leftPadding: Kirigami.Units.largeSpacing
    rightPadding: Kirigami.Units.largeSpacing
    focusPolicy: Qt.NoFocus

    contentItem: QQC2.Label {
        text: root.text
        horizontalAlignment: Text.AlignHCenter
        verticalAlignment: Text.AlignVCenter
        elide: Text.ElideRight
        opacity: root.current || root.hovered ? 1 : 0.6
    }

    background: Rectangle {
        color: Qt.alpha(Kirigami.Theme.textColor, root.hovered && !root.current ? 0.06 : 0)

        Rectangle {
            anchors.bottom: parent.bottom
            width: parent.width
            height: 2
            visible: root.current
            color: Kirigami.Theme.highlightColor
        }
    }
}
