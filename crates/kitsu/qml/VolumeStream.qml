import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.plasma.private.volume as Volume
import kitsu

RowLayout {
    id: root

    required property var model
    required property AppIconLookup appIcons
    required property string fallbackIcon
    required property string mutedIcon

    readonly property string label: {
        const app = root.model.Client?.name || root.model.Name || qsTr("Unknown");
        const media = root.model.Properties["media.name"];
        return media ? `${app} • ${media}` : app;
    }

    readonly property string iconName: {
        if (root.model.IconName)
            return root.model.IconName;
        const names = ["application.process.binary", "application.name", "node.name"].map(key => root.model.Properties[key]).filter(Boolean);
        return root.appIcons.find(names) || root.fallbackIcon;
    }

    function setVolume(volume: real): void {
        root.model.Volume = volume;
    }

    function toggleMuted(): void {
        root.model.Muted = !root.model.Muted;
    }

    spacing: Kirigami.Units.smallSpacing

    QQC2.AbstractButton {
        implicitWidth: Kirigami.Units.iconSizes.medium
        implicitHeight: Kirigami.Units.iconSizes.medium
        focusPolicy: Qt.NoFocus
        text: root.model.Muted ? qsTr("Click to unmute") : qsTr("Click to mute")
        onClicked: root.toggleMuted()

        QQC2.ToolTip.text: text
        QQC2.ToolTip.visible: hovered
        QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay

        contentItem: Item {
            Kirigami.Icon {
                anchors.fill: parent
                source: root.iconName
                fallback: root.fallbackIcon
                opacity: root.model.Muted ? 0.3 : 1
            }
            Kirigami.Icon {
                anchors.centerIn: parent
                width: Kirigami.Units.iconSizes.smallMedium
                height: width
                visible: root.model.Muted
                source: root.mutedIcon
            }
        }
    }

    ColumnLayout {
        Layout.fillWidth: true
        spacing: 0

        QQC2.Label {
            Layout.fillWidth: true
            text: root.label
            textFormat: Text.PlainText
            elide: Text.ElideRight
        }

        RowLayout {
            spacing: Kirigami.Units.smallSpacing

            QQC2.Slider {
                id: slider
                Layout.fillWidth: true
                enabled: root.model.VolumeWritable
                opacity: root.model.Muted ? 0.5 : 1
                from: Volume.PulseAudio.MinimalVolume
                to: Math.max(Volume.PulseAudio.NormalVolume, root.model.Volume)
                value: root.model.Volume
                onMoved: root.setVolume(value)
                onPressedChanged: {
                    if (!pressed)
                        value = Qt.binding(() => root.model.Volume);
                }
            }
            QQC2.Label {
                Layout.minimumWidth: widestPercent.advanceWidth
                horizontalAlignment: Text.AlignRight
                text: qsTr("%1%").arg(Math.round(root.model.Volume / Volume.PulseAudio.NormalVolume * 100))

                TextMetrics {
                    id: widestPercent
                    text: qsTr("%1%").arg(100)
                }
            }
        }
    }
}
