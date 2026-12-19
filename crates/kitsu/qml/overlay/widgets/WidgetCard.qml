import QtQuick
import org.kde.kirigami as Kirigami

Rectangle {
    radius: Kirigami.Units.cornerRadius
    color: Kirigami.Theme.backgroundColor

    Kirigami.Theme.colorSet: Kirigami.Theme.View
    Kirigami.Theme.inherit: false
}
