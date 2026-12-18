pragma ComponentBehavior: Bound

import QtQml
import QtQuick
import org.kde.plasma.private.mpris as Mpris

Instantiator {
    id: root

    property var player: null

    function choose(started: var): void {
        const found = [];
        for (let index = 0; index < root.count; index++) {
            const candidate = root.objectAt(index);
            if (candidate?.container && !candidate.isMultiplexer)
                found.push(candidate);
        }
        const current = found.find(candidate => candidate.container === root.player);
        const playing = started?.playing ? started : current?.playing ? current : found.find(candidate => candidate.playing);
        root.player = (playing ?? current ?? found[0])?.container ?? null;
    }

    model: Mpris.Mpris2Model {}
    onObjectAdded: Qt.callLater(root.choose, null)
    onObjectRemoved: Qt.callLater(root.choose, null)

    delegate: QtObject {
        id: candidate
        required property var container
        required property bool isMultiplexer
        readonly property bool playing: candidate.container?.playbackStatus === Mpris.PlaybackStatus.Playing
        onPlayingChanged: {
            if (!candidate.isMultiplexer)
                root.choose(candidate);
        }
    }
}
