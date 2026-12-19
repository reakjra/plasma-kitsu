import QtQuick
import org.kde.kquickcontrolsaddons as KQuickControlsAddons
import kitsu

Item {
    id: root

    required property SettingsBridge settings

    function toggle(): void {
        const shown = windows.objectAt(0);
        if (shown) {
            shown.fadeOut();
        } else if (!finder.searching) {
            root.settings.reloadFromDisk();
            finder.findScreen((screensJson, screenName) => screenColors.toggle(screensJson, screenName));
        }
    }

    ScreenColors {
        id: screenColors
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
        id: windows
        model: Application.screens.filter(screen => screen.name === screenColors.screen)
        onObjectRemoved: cleaner.restart()

        delegate: ColorPickerWindow {
            required property var modelData
            targetScreen: modelData
            colors: screenColors
            options: JSON.parse(root.settings.colorPickerJson())
            onPicked: text => {
                clipboard.content = text;
                if (options.notify)
                    screenColors.announce(qsTr("Color copied"), text);
            }
        }
    }
}
