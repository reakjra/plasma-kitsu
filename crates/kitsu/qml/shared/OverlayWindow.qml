import QtQuick
import org.kde.layershell as LayerShell
import kitsu

Window {
    id: root

    required property var targetScreen
    property int keyboard: LayerShell.Window.KeyboardInteractivityExclusive
    property var inputAreas: null

    function applyInputAreas(): void {
        if (root.inputAreas === null)
            inputRegion.acceptEverywhere(root);
        else
            inputRegion.acceptOnly(root, JSON.stringify(root.inputAreas));
    }

    color: "transparent"
    screen: root.targetScreen
    x: root.targetScreen.virtualX
    y: root.targetScreen.virtualY
    width: root.targetScreen.width
    height: root.targetScreen.height

    LayerShell.Window.scope: "utility"
    LayerShell.Window.layer: LayerShell.Window.LayerOverlay
    LayerShell.Window.anchors: LayerShell.Window.AnchorTop | LayerShell.Window.AnchorBottom | LayerShell.Window.AnchorLeft | LayerShell.Window.AnchorRight
    LayerShell.Window.exclusionZone: -1
    LayerShell.Window.keyboardInteractivity: root.keyboard

    onInputAreasChanged: root.applyInputAreas()
    Component.onCompleted: root.applyInputAreas()

    InputRegion {
        id: inputRegion
    }
}
