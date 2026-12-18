import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import kitsu

OverlayWidget {
    id: root

    property string current: ""
    property string error: ""

    function refresh(): void {
        root.current = limiter.current();
    }

    function apply(): void {
        if (!field.acceptableInput)
            return;
        root.error = limiter.apply(parseInt(field.text));
        field.clear();
        root.refresh();
        if (root.error === "")
            appliedTimer.restart();
        else
            appliedTimer.stop();
    }

    minimumHeight: root.chromeHeight + content.implicitHeight + 2 * Kirigami.Units.largeSpacing

    Component.onCompleted: root.refresh()

    Connections {
        target: root.overlay
        function onOpenChanged(): void {
            root.refresh();
        }
    }

    FpsLimit {
        id: limiter
    }

    Timer {
        id: appliedTimer
        interval: 1000
    }

    WidgetCard {
        anchors.fill: parent

        ColumnLayout {
            id: content
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.verticalCenter: parent.verticalCenter
            anchors.margins: Kirigami.Units.largeSpacing
            spacing: Kirigami.Units.smallSpacing

            RowLayout {
                spacing: Kirigami.Units.smallSpacing

                QQC2.TextField {
                    id: field
                    Layout.fillWidth: true
                    placeholderText: root.current === "" ? qsTr("Set FPS limit") : qsTr("Set FPS limit (now %1)").arg(root.current)
                    inputMethodHints: Qt.ImhDigitsOnly
                    validator: IntValidator {
                        bottom: 0
                        top: 9999
                    }
                    onAccepted: root.apply()
                }
                TitleButton {
                    enabled: field.acceptableInput || appliedTimer.running
                    icon.name: appliedTimer.running ? "dialog-ok-apply" : "document-save"
                    text: qsTr("Apply (0 is unlimited)")
                    onClicked: root.apply()
                }
            }

            QQC2.Label {
                Layout.fillWidth: true
                visible: root.error !== ""
                text: root.error
                textFormat: Text.PlainText
                color: Kirigami.Theme.negativeTextColor
                wrapMode: Text.Wrap
            }
        }
    }
}
