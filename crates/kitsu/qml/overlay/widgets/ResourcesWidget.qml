pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import kitsu

OverlayWidget {
    id: root

    readonly property var resources: JSON.parse(root.overlay.resources)
    readonly property int currentTab: Math.max(0, Math.min(root.placement.tab, root.resources.length - 1))
    readonly property var resource: root.resources[root.currentTab] ?? null
    readonly property var history: root.resource?.history ?? []
    readonly property string usage: `${((root.history[root.history.length - 1] ?? 0) * 100).toFixed(1)}%`

    minimumHeight: root.chromeHeight + content.implicitHeight + 2 * Kirigami.Units.smallSpacing

    WidgetCard {
        anchors.fill: parent

        ColumnLayout {
            id: content
            anchors.fill: parent
            anchors.margins: Kirigami.Units.smallSpacing
            spacing: Kirigami.Units.largeSpacing

            RowLayout {
                Layout.fillWidth: true
                spacing: 0

                Repeater {
                    model: root.resources.length

                    FlatTab {
                        required property int index
                        Layout.fillWidth: true
                        Layout.preferredWidth: 1
                        Layout.preferredHeight: 2 * Kirigami.Units.gridUnit
                        text: root.resources[index]?.name ?? ""
                        current: root.currentTab === index
                        onClicked: root.set({
                            tab: index
                        })
                    }
                }
            }

            RowLayout {
                Layout.fillWidth: true
                Layout.fillHeight: true
                Layout.margins: Kirigami.Units.smallSpacing
                visible: root.resource !== null
                spacing: Kirigami.Units.largeSpacing

                ColumnLayout {
                    Layout.alignment: Qt.AlignTop
                    Layout.fillWidth: false
                    Layout.preferredWidth: 6 * Kirigami.Units.gridUnit
                    Layout.maximumWidth: Layout.preferredWidth
                    spacing: 0

                    Kirigami.Heading {
                        text: root.usage
                    }
                    QQC2.Label {
                        Layout.fillWidth: true
                        text: qsTr("of %1").arg(root.resource?.capacity ?? "")
                        wrapMode: Text.Wrap
                        opacity: 0.7
                    }
                }

                Rectangle {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    Layout.minimumHeight: 3 * Kirigami.Units.gridUnit
                    radius: Kirigami.Units.cornerRadius
                    color: Qt.alpha(Kirigami.Theme.highlightColor, 0.1)

                    Graph {
                        anchors.fill: parent
                        values: root.history
                        points: root.overlay.historyLength
                    }
                }
            }

            ColumnLayout {
                Layout.fillWidth: true
                Layout.margins: Kirigami.Units.smallSpacing
                spacing: Kirigami.Units.smallSpacing

                Repeater {
                    model: root.resource?.details.length ?? 0

                    RowLayout {
                        id: detailRow
                        required property int index
                        readonly property var detail: root.resource?.details[index]

                        QQC2.Label {
                            text: detailRow.detail?.label ?? ""
                            font.bold: true
                        }
                        QQC2.Label {
                            Layout.fillWidth: true
                            horizontalAlignment: Text.AlignRight
                            text: detailRow.detail?.value ?? ""
                            elide: Text.ElideRight
                        }
                    }
                }
            }
        }

        Kirigami.PlaceholderMessage {
            anchors.centerIn: parent
            width: parent.width - 2 * Kirigami.Units.gridUnit
            visible: root.resource === null
            text: qsTr("Waiting for data...")
        }
    }
}
