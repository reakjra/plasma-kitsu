pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.kitemmodels as KItemModels
import org.kde.plasma.private.volume as Volume
import kitsu

OverlayWidget {
    id: root

    minimumHeight: 14 * Kirigami.Units.gridUnit

    AppIconLookup {
        id: appIcons
    }

    component Page: ColumnLayout {
        id: page

        required property var streams
        required property var devices
        required property var defaultDevice
        required property string fallbackIcon
        required property string mutedIcon

        spacing: Kirigami.Units.largeSpacing

        ListView {
            id: streamList
            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true
            boundsBehavior: Flickable.StopAtBounds
            spacing: Kirigami.Units.largeSpacing
            model: Volume.PulseObjectFilterModel {
                sourceModel: page.streams
                filters: [
                    {
                        role: "VirtualStream",
                        value: false
                    },
                    {
                        role: "HasVolume",
                        value: true
                    }
                ]
            }
            QQC2.ScrollBar.vertical: ThinScrollBar {}

            Kirigami.WheelHandler {
                target: streamList
            }

            delegate: VolumeStream {
                width: streamList.width - Kirigami.Units.largeSpacing
                appIcons: appIcons
                fallbackIcon: page.fallbackIcon
                mutedIcon: page.mutedIcon
            }

            Kirigami.PlaceholderMessage {
                anchors.centerIn: parent
                width: parent.width - 2 * Kirigami.Units.gridUnit
                visible: streamList.count === 0
                text: qsTr("No applications")
            }
        }

        QQC2.ComboBox {
            id: deviceSelector

            function deviceAt(row: int): var {
                return deviceModel.data(deviceModel.index(row, 0), deviceModel.KItemModels.KRoleNames.role("PulseObject"));
            }

            Layout.fillWidth: true
            focusPolicy: Qt.NoFocus
            textRole: "Description"
            model: Volume.PulseObjectFilterModel {
                id: deviceModel
                sourceModel: page.devices
            }
            currentIndex: {
                for (let row = 0; row < count; row++) {
                    if (deviceAt(row) === page.defaultDevice)
                        return row;
                }
                return -1;
            }
            onActivated: index => deviceAt(index).default = true

            popup.popupType: QQC2.Popup.Item
            popup.y: -popup.height
        }
    }

    WidgetCard {
        anchors.fill: parent

        ColumnLayout {
            anchors.fill: parent
            anchors.margins: Kirigami.Units.smallSpacing
            spacing: Kirigami.Units.largeSpacing

            RowLayout {
                Layout.fillWidth: true
                spacing: 0

                Repeater {
                    model: [qsTr("Output"), qsTr("Input")]

                    FlatTab {
                        required property int index
                        required property string modelData
                        Layout.fillWidth: true
                        Layout.preferredWidth: 1
                        Layout.preferredHeight: 2 * Kirigami.Units.gridUnit
                        text: modelData
                        current: root.placement.tab === index
                        onClicked: root.set({
                            tab: index
                        })
                    }
                }
            }

            StackLayout {
                Layout.fillWidth: true
                Layout.fillHeight: true
                Layout.margins: Kirigami.Units.smallSpacing
                currentIndex: root.placement.tab

                Page {
                    streams: Volume.SinkInputModel {}
                    devices: Volume.SinkModel {}
                    defaultDevice: Volume.Server.defaultSink
                    fallbackIcon: "audio-volume-high"
                    mutedIcon: "audio-volume-muted"
                }
                Page {
                    streams: Volume.SourceOutputModel {}
                    devices: Volume.SourceModel {}
                    defaultDevice: Volume.Server.defaultSource
                    fallbackIcon: "audio-input-microphone"
                    mutedIcon: "microphone-sensitivity-muted"
                }
            }
        }
    }
}
