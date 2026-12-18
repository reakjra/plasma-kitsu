pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.layershell as LayerShell
import kitsu

OverlayWindow {
    id: root

    required property Overlay overlay
    property var clickableAreas: []

    function refreshInput(): void {
        const areas = [];
        for (let index = 0; index < widgets.count; index++) {
            const widget = widgets.itemAt(index)?.item;
            if (widget?.acceptsPinnedInput)
                areas.push(widget.contentArea());
        }
        root.clickableAreas = areas;
    }

    visible: true
    inputAreas: root.overlay.interactive ? null : root.clickableAreas
    keyboard: root.overlay.interactive ? LayerShell.Window.KeyboardInteractivityExclusive : root.clickableAreas.length > 0 ? LayerShell.Window.KeyboardInteractivityOnDemand : LayerShell.Window.KeyboardInteractivityNone

    Component.onDestruction: root.overlay.surfaceReady = false
    onFrameSwapped: root.overlay.surfaceReady = true

    Shortcut {
        enabled: root.overlay.interactive
        sequence: "Esc"
        onActivated: root.overlay.open = false
    }

    Rectangle {
        anchors.fill: parent
        color: Qt.alpha("black", 0.5)
        visible: root.overlay.options.darken_screen
        opacity: root.overlay.presence
    }

    Item {
        id: canvas
        anchors.fill: parent

        MouseArea {
            anchors.fill: parent
            onClicked: root.overlay.open = false
        }

        Repeater {
            id: widgets
            model: root.overlay.widgets

            Loader {
                id: loader
                required property var modelData
                active: root.overlay.openWidgets.includes(modelData.identifier)
                z: item?.active ? 2 : 1

                Component.onCompleted: setSource(`${modelData.identifier.charAt(0).toUpperCase()}${modelData.identifier.slice(1)}Widget.qml`, {
                    overlay: root.overlay,
                    canvas: canvas,
                    identifier: modelData.identifier,
                    title: modelData.title,
                    iconName: modelData.icon
                })
                onItemChanged: Qt.callLater(root.refreshInput)

                Connections {
                    target: loader.item
                    function onContentAreaChanged(): void {
                        Qt.callLater(root.refreshInput);
                    }
                }
            }
        }

        FloatingPanel {
            anchors.horizontalCenter: parent.horizontalCenter
            anchors.top: parent.top
            anchors.topMargin: 2 * Kirigami.Units.gridUnit
            z: 3
            width: taskbar.implicitWidth + 2 * Kirigami.Units.largeSpacing
            height: taskbar.implicitHeight + 2 * Kirigami.Units.smallSpacing
            visible: root.overlay.presence > 0
            opacity: root.overlay.presence

            RowLayout {
                id: taskbar
                anchors.centerIn: parent
                spacing: Kirigami.Units.largeSpacing

                TitleButton {
                    icon.name: "settings-configure"
                    icon.width: Kirigami.Units.iconSizes.medium
                    icon.height: Kirigami.Units.iconSizes.medium
                    text: qsTr("Settings")
                    onClicked: root.overlay.openSettings()
                }

                Kirigami.Separator {
                    Layout.fillHeight: true
                }

                Repeater {
                    model: root.overlay.widgets

                    QQC2.ToolButton {
                        id: widgetButton
                        required property var modelData
                        checkable: true
                        checked: root.overlay.openWidgets.includes(modelData.identifier)
                        display: QQC2.AbstractButton.IconOnly
                        icon.name: modelData.icon
                        icon.width: Kirigami.Units.iconSizes.medium
                        icon.height: Kirigami.Units.iconSizes.medium
                        text: modelData.title
                        focusPolicy: Qt.NoFocus
                        onClicked: root.overlay.toggleWidget(modelData.identifier)

                        QQC2.ToolTip.text: text
                        QQC2.ToolTip.visible: hovered
                        QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay

                        TapHandler {
                            acceptedButtons: Qt.RightButton
                            onTapped: root.overlay.centerRequested(widgetButton.modelData.identifier)
                        }
                    }
                }

                Kirigami.Separator {
                    Layout.fillHeight: true
                }

                Kirigami.Heading {
                    id: clock
                    function update(): void {
                        text = new Date().toLocaleTimeString(Qt.locale(), Locale.ShortFormat);
                    }

                    font.pointSize: Math.round(Kirigami.Theme.defaultFont.pointSize * 1.8)
                    Component.onCompleted: update()

                    Timer {
                        interval: 1000
                        repeat: true
                        running: root.overlay.interactive
                        triggeredOnStart: true
                        onTriggered: clock.update()
                    }
                }
            }
        }
    }
}
