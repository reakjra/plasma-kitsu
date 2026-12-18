pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.layershell as LayerShell
import kitsu

OverlayWindow {
    id: root

    required property ScreenTranslator translator
    required property ApiKeyring keyring
    required property int boxOpacity
    readonly property var boxes: JSON.parse(root.translator.boxes)

    property bool ready: false
    property bool closing: false
    property real presence: root.ready && !root.closing ? 1 : 0

    function fadeOut(): void {
        root.closing = true;
        if (root.presence === 0)
            root.translator.dismiss();
    }

    visible: true
    inputAreas: root.closing ? [] : null
    keyboard: root.closing ? LayerShell.Window.KeyboardInteractivityNone : LayerShell.Window.KeyboardInteractivityExclusive
    onFrameSwapped: root.ready = true
    onPresenceChanged: {
        if (root.closing && root.presence === 0)
            root.translator.dismiss();
    }

    Behavior on presence {
        FadeAnimation {}
    }

    Component.onCompleted: root.keyring.load()

    Shortcut {
        sequence: "Esc"
        onActivated: root.fadeOut()
    }

    component Region: Rectangle {
        required property var modelData
        x: modelData.x
        y: modelData.y
        width: modelData.width
        height: modelData.height
        rotation: modelData.rotation
        transformOrigin: Item.TopLeft
        radius: 4
    }

    Rectangle {
        anchors.fill: parent
        color: "black"
        opacity: root.presence

        MouseArea {
            property point grabbed

            anchors.fill: parent
            cursorShape: Qt.SizeAllCursor
            onPressed: mouse => grabbed = Qt.point(mouse.x - content.x, mouse.y - content.y)
            onPositionChanged: mouse => {
                content.x = mouse.x - grabbed.x;
                content.y = mouse.y - grabbed.y;
            }
            onWheel: event => {
                const zoomed = Math.max(0.1, Math.min(content.scale * (event.angleDelta.y > 0 ? 1.1 : 0.9), 5));
                const ratio = zoomed / content.scale;
                content.x = event.x - (event.x - content.x) * ratio;
                content.y = event.y - (event.y - content.y) * ratio;
                content.scale = zoomed;
            }
        }

        Item {
            id: content

            readonly property real pixelScale: screenshot.implicitWidth > 0 ? width / screenshot.implicitWidth : 1

            width: root.width
            height: root.height
            transformOrigin: Item.TopLeft

            Image {
                id: screenshot
                anchors.fill: parent
                cache: false
                source: root.translator.image
            }

            Item {
                id: blurMask
                anchors.fill: parent
                layer.enabled: true
                visible: false

                Item {
                    scale: content.pixelScale
                    transformOrigin: Item.TopLeft

                    Repeater {
                        model: root.boxes
                        Region {}
                    }
                }
            }

            MaskedBlur {
                anchors.fill: parent
                visible: root.boxes.length > 0
                source: screenshot
                maskSource: blurMask
            }

            Item {
                scale: content.pixelScale
                transformOrigin: Item.TopLeft

                Repeater {
                    model: root.boxes

                    Region {
                        id: region
                        color: Qt.alpha(modelData.colors.background, root.boxOpacity / 100)

                        SqueezedText {
                            anchors.fill: parent
                            text: region.modelData.text
                            color: region.modelData.colors.text
                        }
                    }
                }
            }
        }

        Rectangle {
            anchors.fill: parent
            color: Qt.alpha("black", 0.7)
            opacity: root.translator.loading || root.translator.error !== "" ? 1 : 0
            visible: opacity > 0

            Kirigami.Theme.colorSet: Kirigami.Theme.Complementary
            Kirigami.Theme.inherit: false

            Behavior on opacity {
                NumberAnimation {
                    duration: Kirigami.Units.longDuration
                }
            }

            Kirigami.LoadingPlaceholder {
                anchors.centerIn: parent
                visible: root.translator.error === ""
                text: qsTr("Translating screen...")
            }

            Kirigami.PlaceholderMessage {
                anchors.centerIn: parent
                width: Math.min(parent.width - 4 * Kirigami.Units.gridUnit, 30 * Kirigami.Units.gridUnit)
                visible: root.translator.error !== ""
                icon.name: "dialog-error"
                text: qsTr("Cannot translate the screen")
                explanation: root.translator.error
            }
        }

        FloatingPanel {
            anchors.horizontalCenter: parent.horizontalCenter
            anchors.bottom: parent.bottom
            anchors.bottomMargin: Kirigami.Units.largeSpacing
            width: toolbar.implicitWidth + 2 * Kirigami.Units.smallSpacing
            height: toolbar.implicitHeight + 2 * Kirigami.Units.smallSpacing

            RowLayout {
                id: toolbar
                anchors.centerIn: parent
                spacing: Kirigami.Units.smallSpacing

                QQC2.ToolButton {
                    id: keysButton
                    icon.name: "password-show-on"
                    text: qsTr("API keys")
                    checkable: true
                }

                Kirigami.PasswordField {
                    Layout.preferredWidth: 14 * Kirigami.Units.gridUnit
                    visible: keysButton.checked
                    placeholderText: qsTr("Google Vision API key")
                    text: root.keyring.googleVision
                    onEditingFinished: root.keyring.storeGoogleVision(text)
                }

                Kirigami.PasswordField {
                    Layout.preferredWidth: 14 * Kirigami.Units.gridUnit
                    visible: keysButton.checked
                    placeholderText: qsTr("DeepL API key")
                    text: root.keyring.deepl
                    onEditingFinished: root.keyring.storeDeepl(text)
                }

                QQC2.ToolButton {
                    icon.name: "window-close"
                    text: qsTr("Close")
                    onClicked: root.fadeOut()
                }
            }
        }
    }
}
