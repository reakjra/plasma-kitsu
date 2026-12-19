pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import kitsu

Item {
    id: root

    required property int pid
    required property string name
    required property string command
    required property string user
    required property real cpuPercent
    required property real memoryPercent
    required property string memory
    required property string status

    required property bool expanded
    required property int cpuWidth
    required property int memoryWidth
    required property int actionWidth

    readonly property bool stubborn: root.status === "stubborn"
    readonly property bool gone: root.status === "gone"

    signal toggled
    signal terminateRequested
    signal killRequested

    implicitHeight: content.implicitHeight
    opacity: root.gone ? 0.4 : 1

    Rectangle {
        anchors.fill: parent
        radius: Kirigami.Units.cornerRadius
        color: Qt.alpha(Kirigami.Theme.textColor, hover.hovered || root.expanded ? 0.06 : 0)
    }

    HoverHandler {
        id: hover
    }

    TapHandler {
        onTapped: root.toggled()
    }

    ColumnLayout {
        id: content
        width: parent.width
        spacing: 0

        RowLayout {
            Layout.fillWidth: true
            Layout.leftMargin: Kirigami.Units.largeSpacing
            spacing: Kirigami.Units.smallSpacing

            QQC2.Label {
                Layout.fillWidth: true
                text: root.name
                textFormat: Text.PlainText
                elide: Text.ElideRight
            }
            QQC2.Label {
                Layout.preferredWidth: root.cpuWidth
                horizontalAlignment: Text.AlignRight
                text: `${root.cpuPercent.toFixed(1)}%`
                color: root.cpuPercent > 50 ? Kirigami.Theme.negativeTextColor : root.cpuPercent > 25 ? Kirigami.Theme.neutralTextColor : Kirigami.Theme.textColor
            }
            QQC2.Label {
                Layout.preferredWidth: root.memoryWidth
                horizontalAlignment: Text.AlignRight
                text: root.memory
            }
            Item {
                Layout.preferredWidth: root.actionWidth
                implicitHeight: endButton.implicitHeight

                TitleButton {
                    id: endButton
                    anchors.centerIn: parent
                    enabled: root.status === "running" || root.stubborn
                    icon.name: root.stubborn ? "edit-bomb" : "process-stop"
                    icon.width: Kirigami.Units.iconSizes.small
                    icon.height: Kirigami.Units.iconSizes.small
                    text: root.stubborn ? qsTr("%1 is still running, force kill it").arg(root.name) : qsTr("End %1 (PID %2)").arg(root.name).arg(root.pid)
                    onClicked: {
                        if (root.stubborn)
                            root.killRequested();
                        else
                            root.terminateRequested();
                    }
                }
            }
        }

        ColumnLayout {
            Layout.fillWidth: true
            Layout.leftMargin: 2 * Kirigami.Units.largeSpacing
            Layout.rightMargin: 2 * Kirigami.Units.largeSpacing
            Layout.bottomMargin: Kirigami.Units.largeSpacing
            visible: root.expanded
            spacing: Kirigami.Units.smallSpacing

            Repeater {
                model: root.expanded ? [[qsTr("PID"), root.pid], [qsTr("User"), root.user], [qsTr("Memory"), `${root.memoryPercent.toFixed(1)}% (${root.memory})`], [qsTr("Command"), root.command]] : []

                RowLayout {
                    id: detail
                    required property var modelData
                    spacing: Kirigami.Units.largeSpacing

                    QQC2.Label {
                        Layout.alignment: Qt.AlignTop
                        text: detail.modelData[0]
                        opacity: 0.7
                    }
                    QQC2.Label {
                        Layout.fillWidth: true
                        horizontalAlignment: Text.AlignRight
                        text: detail.modelData[1]
                        textFormat: Text.PlainText
                        wrapMode: Text.WrapAnywhere
                        maximumLineCount: 6
                        elide: Text.ElideRight
                    }
                }
            }

            QQC2.Button {
                Layout.alignment: Qt.AlignRight
                enabled: !root.gone
                focusPolicy: Qt.NoFocus
                icon.name: "edit-bomb"
                text: qsTr("Force Kill")
                onClicked: root.killRequested()
            }
        }
    }
}
