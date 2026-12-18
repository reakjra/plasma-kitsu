pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import kitsu

Item {
    id: root

    required property Overlay overlay
    required property Item canvas
    required property string identifier
    required property string title
    required property string iconName

    property int minimumWidth: 16 * Kirigami.Units.gridUnit
    property int minimumHeight: 10 * Kirigami.Units.gridUnit
    property bool allowOffscreen: false
    property bool decorative: false
    property bool fades: !root.decorative
    default property alias content: contentItem.data

    readonly property var placement: root.overlay.placements[root.identifier]
    readonly property bool interactive: root.overlay.interactive
    readonly property bool clickthrough: root.decorative || root.placement.clickthrough
    readonly property real restingOpacity: !root.placement.pinned ? 0 : root.fades && root.clickthrough ? root.overlay.options.clickthrough_opacity / 100 : 1
    readonly property real shownOpacity: root.restingOpacity + (1 - root.restingOpacity) * root.overlay.presence
    readonly property real chromeOpacity: root.shownOpacity > 0 ? root.overlay.presence / root.shownOpacity : 0
    readonly property bool acceptsPinnedInput: root.placement.pinned && !root.clickthrough
    readonly property bool active: dragHandler.active
    readonly property int resizeMargin: Kirigami.Units.largeSpacing
    readonly property int frameMargin: Kirigami.Units.smallSpacing
    readonly property int chromeHeight: titleBar.implicitHeight + 3 * root.frameMargin
    readonly property int centeredX: Math.round(root.canvas.width / 2) - Math.floor(contentItem.width / 2) - root.frameMargin
    readonly property int centeredY: Math.round(root.canvas.height / 2) - Math.floor(contentItem.height / 2) - root.chromeHeight + root.frameMargin

    property rect geometry
    property bool centered: false
    property point detour
    property real travel: 0

    readonly property int targetX: root.centered ? root.centeredX : root.within(root.geometry.x, root.width, root.canvas.width)
    readonly property int targetY: root.centered ? root.centeredY : root.within(root.geometry.y, root.height, root.canvas.height)

    signal contentAreaChanged

    function contentArea(): rect {
        return contentItem.mapToItem(null, 0, 0, contentItem.width, contentItem.height);
    }

    function within(position: real, size: real, room: real): int {
        const overhang = root.allowOffscreen ? size - root.resizeMargin : 0;
        return Math.round(Math.max(-overhang, Math.min(position, room - size + overhang)));
    }

    function settle(): void {
        root.geometry = Qt.rect(root.targetX, root.targetY, root.width, root.height);
        root.overlay.place(root.identifier, {
            centered: root.centered,
            x: root.targetX,
            y: root.targetY,
            width: root.width,
            height: root.height
        });
        root.contentAreaChanged();
    }

    function center(): void {
        const start = Qt.point(root.x, root.y);
        root.centered = true;
        root.detour = Qt.point(start.x - root.targetX, start.y - root.targetY);
        root.settle();
        glide.restart();
    }

    function release(): void {
        glide.stop();
        root.geometry = Qt.rect(root.x, root.y, root.width, root.height);
        root.travel = 0;
        root.centered = false;
    }

    function set(changes: var): void {
        root.overlay.place(root.identifier, changes);
    }

    x: root.targetX + Math.round(root.detour.x * root.travel)
    y: root.targetY + Math.round(root.detour.y * root.travel)
    width: root.decorative ? root.minimumWidth : Math.round(Math.max(root.geometry.width, root.minimumWidth))
    height: root.decorative ? root.minimumHeight : Math.round(Math.max(root.geometry.height, root.minimumHeight))
    visible: root.overlay.presence > 0 || root.placement.pinned

    onAcceptsPinnedInputChanged: root.contentAreaChanged()
    Component.onCompleted: {
        root.geometry = Qt.rect(root.placement.x, root.placement.y, root.placement.width, root.placement.height);
        root.centered = root.placement.centered;
    }

    NumberAnimation {
        id: glide
        target: root
        property: "travel"
        from: 1
        to: 0
        duration: Kirigami.Units.longDuration
        easing.type: Easing.OutCubic
        onFinished: root.contentAreaChanged()
    }

    Connections {
        target: root.overlay
        function onCenterRequested(identifier: string): void {
            if (identifier === root.identifier)
                root.center();
        }
    }

    component ResizeHandle: MouseArea {
        required property int horizontal
        required property int vertical
        property point origin
        property rect start

        enabled: root.interactive
        width: horizontal === 0 ? root.width - 2 * root.resizeMargin : root.resizeMargin
        height: vertical === 0 ? root.height - 2 * root.resizeMargin : root.resizeMargin
        x: horizontal < 0 ? 0 : horizontal > 0 ? root.width - width : root.resizeMargin
        y: vertical < 0 ? 0 : vertical > 0 ? root.height - height : root.resizeMargin
        cursorShape: horizontal === 0 ? Qt.SizeVerCursor : vertical === 0 ? Qt.SizeHorCursor : horizontal === vertical ? Qt.SizeFDiagCursor : Qt.SizeBDiagCursor

        onPressed: mouse => {
            root.release();
            origin = mapToItem(root.canvas, mouse.x, mouse.y);
            start = Qt.rect(root.x, root.y, root.width, root.height);
        }
        onPositionChanged: mouse => {
            const pointer = mapToItem(root.canvas, mouse.x, mouse.y);
            const width = Math.max(root.minimumWidth, start.width + (pointer.x - origin.x) * horizontal);
            const height = Math.max(root.minimumHeight, start.height + (pointer.y - origin.y) * vertical);
            root.geometry = Qt.rect(horizontal < 0 ? start.x + start.width - width : start.x, vertical < 0 ? start.y + start.height - height : start.y, width, height);
        }
        onReleased: root.settle()
    }

    Item {
        id: fadeGroup
        readonly property int shadowRoom: 2 * Kirigami.Units.gridUnit

        anchors.fill: parent
        anchors.margins: -shadowRoom
        opacity: root.shownOpacity
        layer.enabled: root.shownOpacity > 0 && root.shownOpacity < 1

        Item {
            anchors.fill: parent
            anchors.margins: fadeGroup.shadowRoom

            FloatingPanel {
                anchors.fill: parent
                anchors.bottomMargin: root.decorative ? root.height - root.chromeHeight : 0
                visible: root.overlay.presence > 0
                opacity: root.chromeOpacity
            }

            ColumnLayout {
                anchors.fill: parent
                anchors.margins: root.frameMargin
                spacing: root.frameMargin

                RowLayout {
                    id: titleBar
                    Layout.fillWidth: true
                    opacity: root.chromeOpacity
                    enabled: root.interactive
                    spacing: Kirigami.Units.smallSpacing

                    DragHandler {
                        id: dragHandler
                        property point start
                        target: null
                        onActiveChanged: {
                            if (active) {
                                root.release();
                                start = Qt.point(root.x, root.y);
                            } else {
                                root.settle();
                            }
                        }
                        onActiveTranslationChanged: {
                            if (active)
                                root.geometry = Qt.rect(start.x + activeTranslation.x, start.y + activeTranslation.y, root.width, root.height);
                        }
                    }

                    Kirigami.Icon {
                        Layout.leftMargin: Kirigami.Units.smallSpacing
                        implicitWidth: Kirigami.Units.iconSizes.smallMedium
                        implicitHeight: Kirigami.Units.iconSizes.smallMedium
                        source: root.iconName
                    }

                    QQC2.Label {
                        Layout.fillWidth: true
                        text: root.title
                        elide: Text.ElideRight
                    }

                    TitleButton {
                        text: qsTr("Center")
                        icon.name: "zoom-fit-page"
                        onClicked: root.center()
                    }
                    TitleButton {
                        visible: root.overlay.options.show_offscreen_button
                        text: qsTr("Allow offscreen")
                        icon.name: "video-display"
                        checkable: true
                        checked: root.allowOffscreen
                        onToggled: root.allowOffscreen = checked
                    }
                    TitleButton {
                        visible: root.placement.pinned && !root.decorative
                        text: qsTr("Clickable when pinned")
                        icon.name: "input-mouse"
                        checkable: true
                        checked: !root.placement.clickthrough
                        onToggled: root.set({
                            clickthrough: !checked
                        })
                    }
                    TitleButton {
                        text: qsTr("Pin")
                        icon.name: "window-pin"
                        checkable: true
                        checked: root.placement.pinned
                        onToggled: root.set({
                            pinned: checked
                        })
                    }
                    TitleButton {
                        text: qsTr("Close")
                        icon.name: "window-close"
                        onClicked: root.overlay.toggleWidget(root.identifier)
                    }
                }

                Item {
                    id: contentItem
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                }
            }
        }
    }

    Repeater {
        model: root.decorative ? [] : [[-1, 0], [1, 0], [0, -1], [0, 1], [-1, -1], [1, -1], [-1, 1], [1, 1]]

        ResizeHandle {
            required property var modelData
            horizontal: modelData[0]
            vertical: modelData[1]
        }
    }
}
