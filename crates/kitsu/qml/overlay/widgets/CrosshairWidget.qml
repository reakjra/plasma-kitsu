import QtQuick
import org.kde.kirigami as Kirigami
import kitsu

OverlayWidget {
    id: root

    decorative: true
    minimumWidth: 14 * Kirigami.Units.gridUnit
    minimumHeight: root.chromeHeight + 8 * Kirigami.Units.gridUnit

    Crosshair {
        anchors.fill: parent
        code: root.overlay.options.crosshair_code
    }
}
