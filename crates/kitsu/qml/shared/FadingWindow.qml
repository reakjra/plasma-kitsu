import QtQuick
import org.kde.layershell as LayerShell
import kitsu

OverlayWindow {
    id: root

    property bool ready: false
    property bool closing: false
    property real presence: root.ready && !root.closing ? 1 : 0

    signal fadedOut

    function fadeOut(): void {
        root.closing = true;
        if (root.presence === 0)
            root.fadedOut();
    }

    visible: true
    inputAreas: root.closing ? [] : null
    keyboard: root.closing ? LayerShell.Window.KeyboardInteractivityNone : LayerShell.Window.KeyboardInteractivityExclusive
    onFrameSwapped: root.ready = true
    onPresenceChanged: {
        if (root.closing && root.presence === 0)
            root.fadedOut();
    }

    Behavior on presence {
        FadeAnimation {}
    }

    Shortcut {
        sequence: "Esc"
        onActivated: root.fadeOut()
    }
}
