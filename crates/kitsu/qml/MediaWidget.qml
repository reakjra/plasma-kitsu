pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.plasma.private.mpris as Mpris
import kitsu

OverlayWidget {
    id: root

    readonly property var player: picker.player
    readonly property bool playing: root.player?.playbackStatus === Mpris.PlaybackStatus.Playing
    readonly property bool hasArt: backdrop.status === Image.Ready
    readonly property string track: {
        const title = root.player?.track ?? "";
        return title.replace(/^\s*((\([^)]*\)|\[[^\]]*\]|\{[^}]*\}|【[^】]*】|《[^》]*》|「[^」]*」|『[^』]*』)\s*)+/, "") || title || qsTr("Untitled");
    }

    function time(microseconds: real): string {
        const seconds = Math.max(0, Math.floor(microseconds / 1000000)) || 0;
        const padded = value => String(value).padStart(2, "0");
        const hours = Math.floor(seconds / 3600);
        const minutes = Math.floor(seconds / 60) % 60;
        return hours > 0 ? `${hours}:${padded(minutes)}:${padded(seconds % 60)}` : `${minutes}:${padded(seconds % 60)}`;
    }

    function seek(microseconds: real): void {
        root.player.position = microseconds;
    }

    minimumWidth: 18 * Kirigami.Units.gridUnit
    minimumHeight: root.chromeHeight + 7 * Kirigami.Units.gridUnit

    PlayerPicker {
        id: picker
    }

    AudioSpectrum {
        id: spectrum
        readonly property bool wanted: root.visible && root.playing && root.overlay.options.media_visualizer
        onWantedChanged: setRunning(wanted)
        Component.onCompleted: setRunning(wanted)
    }

    Timer {
        interval: 1000
        repeat: true
        triggeredOnStart: true
        running: root.visible && root.playing
        onTriggered: root.player.updatePosition()
    }

    component ControlButton: QQC2.ToolButton {
        display: QQC2.AbstractButton.IconOnly
        focusPolicy: Qt.NoFocus
    }

    WidgetCard {
        anchors.fill: parent

        Image {
            id: backdrop
            anchors.fill: parent
            visible: false
            asynchronous: true
            fillMode: Image.PreserveAspectCrop
            source: root.player?.artUrl ?? ""
        }

        Rectangle {
            id: roundedMask
            anchors.fill: parent
            visible: false
            layer.enabled: true
            radius: Kirigami.Units.cornerRadius
        }

        MaskedBlur {
            anchors.fill: parent
            visible: root.hasArt
            source: backdrop
            maskSource: roundedMask
        }

        Rectangle {
            anchors.fill: parent
            visible: root.hasArt
            radius: Kirigami.Units.cornerRadius
            color: Qt.alpha("black", 0.5)
        }

        Graph {
            anchors.fill: parent
            values: JSON.parse(spectrum.levels)
            points: 0
            outlined: false
        }

        RowLayout {
            anchors.fill: parent
            anchors.margins: Kirigami.Units.largeSpacing
            visible: root.player !== null
            spacing: Kirigami.Units.largeSpacing

            Kirigami.Theme.colorSet: root.hasArt ? Kirigami.Theme.Complementary : Kirigami.Theme.View
            Kirigami.Theme.inherit: false

            Item {
                Layout.fillHeight: true
                Layout.preferredWidth: Math.min(height, root.width / 3)

                Kirigami.ShadowedImage {
                    anchors.centerIn: parent
                    width: parent.width
                    height: width
                    visible: root.hasArt
                    radius: Kirigami.Units.cornerRadius
                    fillMode: Image.PreserveAspectCrop
                    source: backdrop.source
                }
                Kirigami.Icon {
                    anchors.centerIn: parent
                    width: Math.min(parent.width, Kirigami.Units.iconSizes.huge)
                    height: width
                    visible: !root.hasArt
                    source: "media-album-track"
                }
            }

            ColumnLayout {
                Layout.fillWidth: true
                Layout.fillHeight: true
                spacing: Kirigami.Units.smallSpacing

                Kirigami.Heading {
                    Layout.fillWidth: true
                    level: 3
                    text: root.track
                    textFormat: Text.PlainText
                    elide: Text.ElideRight
                    color: Kirigami.Theme.textColor
                }
                QQC2.Label {
                    Layout.fillWidth: true
                    text: root.player?.artist ?? ""
                    textFormat: Text.PlainText
                    elide: Text.ElideRight
                    color: Kirigami.Theme.textColor
                    opacity: 0.7
                }
                Item {
                    Layout.fillHeight: true
                }
                QQC2.Slider {
                    id: progress

                    function shownPosition(): real {
                        return Math.min(root.player?.position ?? 0, to);
                    }

                    Layout.fillWidth: true
                    focusPolicy: Qt.NoFocus
                    enabled: root.player?.canSeek ?? false
                    from: 0
                    to: Math.max(1, root.player?.length ?? 1)
                    value: shownPosition()
                    onPressedChanged: {
                        if (pressed)
                            return;
                        root.seek(value);
                        value = Qt.binding(shownPosition);
                    }
                }
                RowLayout {
                    Layout.fillWidth: true
                    spacing: 0

                    QQC2.Label {
                        Layout.fillWidth: true
                        text: `${root.time(progress.value)} / ${root.time(root.player?.length ?? 0)}`
                        color: Kirigami.Theme.textColor
                        opacity: 0.7
                        elide: Text.ElideRight
                    }
                    ControlButton {
                        enabled: root.player?.canGoPrevious ?? false
                        text: qsTr("Previous")
                        icon.name: "media-skip-backward"
                        icon.color: Kirigami.Theme.textColor
                        onClicked: root.player.Previous()
                    }
                    ControlButton {
                        enabled: root.player?.canControl ?? false
                        text: root.playing ? qsTr("Pause") : qsTr("Play")
                        icon.name: root.playing ? "media-playback-pause" : "media-playback-start"
                        icon.color: Kirigami.Theme.textColor
                        onClicked: root.player.PlayPause()
                    }
                    ControlButton {
                        enabled: root.player?.canGoNext ?? false
                        text: qsTr("Next")
                        icon.name: "media-skip-forward"
                        icon.color: Kirigami.Theme.textColor
                        onClicked: root.player.Next()
                    }
                }
            }
        }

        Kirigami.PlaceholderMessage {
            anchors.centerIn: parent
            width: parent.width - 2 * Kirigami.Units.gridUnit
            visible: root.player === null
            text: qsTr("No active player")
        }
    }
}
