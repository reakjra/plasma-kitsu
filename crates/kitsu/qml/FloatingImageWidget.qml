import QtCore
import QtQuick
import QtQuick.Dialogs
import org.kde.kirigami as Kirigami
import kitsu

OverlayWidget {
    id: root

    readonly property string path: root.overlay.options.image_path
    readonly property real scaleFactor: root.overlay.options.image_scale / 100
    readonly property bool loaded: image.status === AnimatedImage.Ready

    function resolved(path: string): string {
        if (path === "" || /^[a-z]+:\/\//i.test(path))
            return path;
        const encoded = path.replace(/^~(?=\/)/, "").split("/").map(encodeURIComponent).join("/");
        return (path.startsWith("~/") ? StandardPaths.writableLocation(StandardPaths.HomeLocation) : "file://") + encoded;
    }

    function zoom(steps: int): void {
        root.overlay.setOptions({
            image_scale: Math.max(5, Math.min(root.overlay.options.image_scale + 5 * steps, 500))
        });
    }

    decorative: true
    fades: true
    minimumWidth: Math.max(17 * Kirigami.Units.gridUnit, image.width + 2 * root.frameMargin)
    minimumHeight: root.chromeHeight + (root.loaded ? image.height : 10 * Kirigami.Units.gridUnit)

    MouseArea {
        anchors.fill: parent
        enabled: root.interactive
        onWheel: wheel => root.zoom(Math.sign(wheel.angleDelta.y))
    }

    AnimatedImage {
        id: image
        anchors.centerIn: parent
        width: Math.round(implicitWidth * root.scaleFactor)
        height: Math.round(implicitHeight * root.scaleFactor)
        visible: root.loaded
        playing: root.visible
        asynchronous: true
        mipmap: true
        source: root.resolved(root.path)
    }

    WidgetCard {
        anchors.fill: parent
        visible: root.overlay.presence > 0 && !root.loaded
        opacity: root.chromeOpacity

        Kirigami.PlaceholderMessage {
            anchors.centerIn: parent
            width: parent.width - 2 * Kirigami.Units.largeSpacing
            type: Kirigami.PlaceholderMessage.Type.Actionable
            text: image.status === AnimatedImage.Loading ? qsTr("Loading...") : image.status === AnimatedImage.Error ? qsTr("Cannot load this image") : qsTr("No image yet")
            helpfulAction: Kirigami.Action {
                text: qsTr("Choose image")
                icon.name: "document-open"
                onTriggered: root.overlay.chooseFile(FileDialog.OpenFile, [qsTr("Images (*.gif *.webp *.png *.jpg *.jpeg *.avif *.jxl *.svg)"), qsTr("All files (*)")], url => root.overlay.setOptions({
                        image_path: LocalPath.of(url)
                    }))
            }
        }
    }
}
