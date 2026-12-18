pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import kitsu

OverlayWidget {
    id: root

    property int expandedPid: -1
    property string sortKey: "cpu"
    property bool descending: true
    readonly property bool aiming: aimHover.hovered
    readonly property bool paused: root.expandedPid !== -1 || root.aiming
    readonly property int cpuWidth: 4 * Kirigami.Units.gridUnit
    readonly property int memoryWidth: 5 * Kirigami.Units.gridUnit
    readonly property int actionWidth: 2 * Kirigami.Units.gridUnit
    readonly property int edgeMargin: Kirigami.Units.largeSpacing

    function sort(key: string): void {
        root.descending = root.sortKey === key ? !root.descending : key !== "name";
        root.sortKey = key;
        processes.sortBy(root.sortKey, root.descending);
    }

    minimumHeight: 16 * Kirigami.Units.gridUnit

    onPausedChanged: {
        if (!root.paused)
            processes.refresh();
    }
    Component.onCompleted: {
        processes.sortBy(root.sortKey, root.descending);
        processes.refresh();
    }

    ProcessModel {
        id: processes
        held: root.paused
    }

    Timer {
        interval: processes.ready ? 2000 : 300
        repeat: true
        running: root.visible && !root.paused
        onTriggered: processes.refresh()
    }

    Timer {
        interval: 250
        repeat: true
        running: processes.ending
        onTriggered: processes.watch()
    }

    component SortHeader: QQC2.AbstractButton {
        id: header
        required property string key
        property int alignment: Text.AlignRight
        readonly property bool current: root.sortKey === key

        focusPolicy: Qt.NoFocus
        onClicked: root.sort(key)

        contentItem: QQC2.Label {
            horizontalAlignment: header.alignment
            text: header.current ? `${header.text} ${root.descending ? "↓" : "↑"}` : header.text
            font.bold: true
            opacity: header.current || header.hovered ? 1 : 0.6
        }
    }

    WidgetCard {
        anchors.fill: parent

        ColumnLayout {
            anchors.fill: parent
            anchors.margins: Kirigami.Units.smallSpacing
            spacing: Kirigami.Units.smallSpacing

            Kirigami.SearchField {
                Layout.fillWidth: true
                placeholderText: qsTr("Search processes...")
                autoAccept: false
                onTextChanged: {
                    root.expandedPid = -1;
                    processes.filter(text);
                }
            }

            RowLayout {
                Layout.fillWidth: true
                Layout.leftMargin: Kirigami.Units.largeSpacing
                Layout.rightMargin: root.edgeMargin
                spacing: Kirigami.Units.smallSpacing

                SortHeader {
                    Layout.fillWidth: true
                    key: "name"
                    alignment: Text.AlignLeft
                    text: qsTr("Process")
                }
                SortHeader {
                    Layout.preferredWidth: root.cpuWidth
                    key: "cpu"
                    text: qsTr("CPU")
                }
                SortHeader {
                    Layout.preferredWidth: root.memoryWidth
                    key: "memory"
                    text: qsTr("RAM")
                }
                Item {
                    Layout.preferredWidth: root.actionWidth
                }
            }

            Kirigami.Separator {
                Layout.fillWidth: true
            }

            ListView {
                id: processList
                Layout.fillWidth: true
                Layout.fillHeight: true
                clip: true
                boundsBehavior: Flickable.StopAtBounds
                model: processes
                QQC2.ScrollBar.vertical: ThinScrollBar {}

                Kirigami.WheelHandler {
                    target: processList
                }

                delegate: ProcessRow {
                    width: processList.width - root.edgeMargin
                    expanded: root.expandedPid === pid
                    cpuWidth: root.cpuWidth
                    memoryWidth: root.memoryWidth
                    actionWidth: root.actionWidth
                    onToggled: root.expandedPid = expanded ? -1 : pid
                    onTerminateRequested: processes.terminate(pid)
                    onKillRequested: processes.kill(pid)
                }

                Item {
                    parent: processList
                    anchors.right: parent.right
                    anchors.rightMargin: root.edgeMargin
                    width: root.actionWidth
                    height: parent.height

                    HoverHandler {
                        id: aimHover
                    }
                }

                Kirigami.PlaceholderMessage {
                    anchors.centerIn: parent
                    width: parent.width - 2 * Kirigami.Units.gridUnit
                    visible: processes.count === 0
                    text: processes.ready ? qsTr("No processes found") : qsTr("Loading processes...")
                }
            }

            RowLayout {
                Layout.fillWidth: true
                Layout.leftMargin: Kirigami.Units.largeSpacing
                Layout.rightMargin: Kirigami.Units.largeSpacing

                QQC2.Label {
                    Layout.fillWidth: true
                    text: processes.error !== "" ? processes.error : processes.count === processes.totalCount ? qsTr("Total: %1").arg(processes.totalCount) : qsTr("Showing %1 of %2").arg(processes.count).arg(processes.totalCount)
                    color: processes.error !== "" ? Kirigami.Theme.negativeTextColor : Kirigami.Theme.textColor
                    elide: Text.ElideRight
                    opacity: 0.7
                }
                QQC2.Label {
                    text: root.paused ? qsTr("Paused") : qsTr("Live")
                    opacity: 0.7
                }
            }
        }
    }
}
