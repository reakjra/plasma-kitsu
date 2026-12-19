pragma ComponentBehavior: Bound

import QtQuick
import org.kde.layershell as LayerShell
import kitsu

Item {
    id: root

    property bool searching: false
    property var callback

    function find(callback: var): void {
        root.callback = callback;
        root.searching = true;
        giveUpTimer.restart();
    }

    function findScreen(callback: var): void {
        root.find(screenName => callback(JSON.stringify(Application.screens.map(screen => ({
                        name: screen.name,
                        x: screen.virtualX,
                        y: screen.virtualY,
                        width: screen.width,
                        height: screen.height
                    }))), screenName));
    }

    function report(screenName: string, position: point, found: bool): void {
        if (!root.searching)
            return;
        giveUpTimer.stop();
        root.searching = false;
        root.callback(screenName, position, found);
    }

    ActiveOutput {
        id: activeOutput
    }

    Timer {
        id: giveUpTimer
        interval: 150
        onTriggered: root.report(activeOutput.name() || Application.screens[0].name, Qt.point(0, 0), false)
    }

    Instantiator {
        active: root.searching
        model: Application.screens

        delegate: OverlayWindow {
            id: probe
            required property var modelData

            targetScreen: modelData
            visible: true
            keyboard: LayerShell.Window.KeyboardInteractivityNone

            MouseArea {
                anchors.fill: parent
                hoverEnabled: true
                onContainsMouseChanged: {
                    if (containsMouse)
                        Qt.callLater(root.report, probe.modelData.name, Qt.point(mouseX, mouseY), true);
                }
            }
        }
    }
}
