import QtQuick
import org.kde.kquickcontrolsaddons as KQuickControlsAddons
import kitsu

Item {
    id: root

    required property SettingsBridge settings

    property bool open: false
    property bool surfaceReady: false
    property string anchorScreen: ""
    property point anchorPoint
    property bool cursorFound: false
    property real presence: root.open && root.surfaceReady ? 1 : 0

    Behavior on presence {
        FadeAnimation {}
    }

    function toggle(): void {
        if (root.open) {
            root.close();
        } else if (root.presence > 0) {
            root.open = true;
        } else if (!finder.searching) {
            root.settings.reloadFromDisk();
            finder.find(root.openAt);
        }
    }

    function openAt(screenName: string, position: point, found: bool): void {
        root.anchorScreen = screenName;
        root.anchorPoint = position;
        root.cursorFound = found;
        root.open = true;
    }

    function close(): void {
        root.open = false;
    }

    function pick(glyph: string): void {
        if (glyph === "")
            return;
        clipboard.content = glyph;
        if (root.settings.closeAfterPick)
            root.close();
    }

    KQuickControlsAddons.Clipboard {
        id: clipboard
    }

    CursorFinder {
        id: finder
    }

    MemoryCleaner {
        id: cleaner
    }

    Instantiator {
        active: root.open || root.presence > 0
        model: Application.screens.filter(screen => screen.name === root.anchorScreen)
        onObjectRemoved: cleaner.restart()

        delegate: GlyphPickerWindow {
            required property var modelData
            targetScreen: modelData
            picker: root
        }
    }
}
