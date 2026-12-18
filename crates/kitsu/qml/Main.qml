import QtQuick
import org.kde.kirigamiaddons.settings as KirigamiSettings
import kitsu

QtObject {
    id: root

    readonly property SettingsBridge settings: SettingsBridge {}

    readonly property GlyphPicker glyphPicker: GlyphPicker {
        settings: root.settings
    }

    readonly property Overlay overlay: Overlay {
        settings: root.settings
        onSettingsRequested: root.configuration.open("overlay")
    }

    readonly property ApiKeyring keyring: ApiKeyring {}

    readonly property ScreenTranslator translator: ScreenTranslator {}

    readonly property CursorFinder finder: CursorFinder {}

    readonly property MemoryCleaner cleaner: MemoryCleaner {}

    readonly property Instantiator translatorWindow: Instantiator {
        model: Application.screens.filter(screen => screen.name === root.translator.screen)
        onObjectRemoved: root.cleaner.restart()

        delegate: ScreenTranslatorWindow {
            required property var modelData
            targetScreen: modelData
            translator: root.translator
            keyring: root.keyring
            boxOpacity: JSON.parse(root.settings.translatorJson()).box_opacity
        }
    }

    function toggleTranslator(): void {
        const shown = root.translatorWindow.objectAt(0);
        if (shown) {
            shown.fadeOut();
            return;
        }
        if (root.finder.searching)
            return;
        root.settings.reloadFromDisk();
        root.finder.find(screenName => root.translator.toggle(JSON.stringify(Application.screens.map(screen => ({
                        name: screen.name,
                        x: screen.virtualX,
                        y: screen.virtualY,
                        width: screen.width,
                        height: screen.height
                    }))), screenName));
    }

    readonly property KirigamiSettings.ConfigurationView configuration: KirigamiSettings.ConfigurationView {
        title: qsTr("Kitsu Settings")
        modules: [
            KirigamiSettings.ConfigurationModule {
                moduleId: "glyphs"
                text: qsTr("Glyph Picker")
                icon.name: "preferences-desktop-emoticons"
                page: () => Qt.createComponent("kitsu", "GlyphPickerPage")
                initialProperties: () => ({
                    settings: root.settings
                })
            },
            KirigamiSettings.ConfigurationModule {
                moduleId: "translator"
                text: qsTr("Screen Translator")
                icon.name: "translate"
                page: () => Qt.createComponent("kitsu", "ScreenTranslatorPage")
                initialProperties: () => ({
                    settings: root.settings,
                    keyring: root.keyring
                })
            },
            KirigamiSettings.ConfigurationModule {
                moduleId: "overlay"
                text: qsTr("Overlay")
                icon.name: "window-duplicate"
                page: () => Qt.createComponent("kitsu", "OverlayPage")
                initialProperties: () => ({
                    settings: root.settings
                })
            }
        ]
    }

    readonly property Remote remote: Remote {
        onRequested: surface => {
            if (surface === "glyphs")
                root.glyphPicker.toggle();
            else if (surface === "translate")
                root.toggleTranslator();
            else if (surface === "overlay")
                root.overlay.toggle();
            else
                root.configuration.open(surface);
        }
        Component.onCompleted: listen()
    }
}
