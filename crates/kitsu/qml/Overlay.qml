import QtQuick
import QtQuick.Dialogs
import kitsu

Item {
    id: root

    required property SettingsBridge settings

    property bool open: false
    readonly property bool interactive: root.open && !fileDialog.visible
    property bool surfaceReady: false
    property real presence: root.interactive && root.surfaceReady ? 1 : 0

    Behavior on presence {
        FadeAnimation {}
    }

    property var options: JSON.parse(root.settings.overlayJson())
    property var placements: JSON.parse(layout.placementsJson())
    property var openWidgets: JSON.parse(layout.openWidgetsJson())
    readonly property bool pinned: root.openWidgets.some(widget => root.placements[widget].pinned)

    readonly property bool monitoring: root.openWidgets.includes("resources")
    readonly property string resources: resourceFeed.resources
    property int historyLength: 0

    function refreshMonitoring(): void {
        root.historyLength = JSON.parse(root.settings.resourcesJson()).history_length;
        if (root.monitoring)
            resourceFeed.start();
        else
            resourceFeed.stop();
    }

    onMonitoringChanged: root.refreshMonitoring()
    Component.onCompleted: root.refreshMonitoring()

    ResourceFeed {
        id: resourceFeed
    }

    readonly property var widgets: [
        {
            identifier: "crosshair",
            title: qsTr("Crosshair"),
            icon: "crosshairs"
        },
        {
            identifier: "notes",
            title: qsTr("Notes"),
            icon: "knotes"
        },
        {
            identifier: "volumeMixer",
            title: qsTr("Volume Mixer"),
            icon: "kmix"
        },
        {
            identifier: "media",
            title: qsTr("Media"),
            icon: "emblem-music-symbolic"
        },
        {
            identifier: "floatingImage",
            title: qsTr("Floating Image"),
            icon: "viewimage"
        },
        {
            identifier: "fpsLimiter",
            title: qsTr("FPS Limiter"),
            icon: "speedometer"
        },
        {
            identifier: "resources",
            title: qsTr("Resources"),
            icon: "utilities-system-monitor"
        },
        {
            identifier: "processMonitor",
            title: qsTr("Process Monitor"),
            icon: "view-process-all"
        }
    ]

    signal centerRequested(identifier: string)
    signal settingsRequested

    function toggle(): void {
        if (root.open) {
            root.open = false;
            return;
        }
        if (finder.searching)
            return;
        root.settings.reloadFromDisk();
        root.refreshMonitoring();
        if (root.pinned || root.presence > 0)
            root.open = true;
        else
            finder.find(root.openOn);
    }

    function openOn(screenName: string): void {
        layout.applyScreen(screenName);
        root.open = true;
    }

    function openSettings(): void {
        root.open = false;
        root.settingsRequested();
    }

    function toggleWidget(identifier: string): void {
        root.openWidgets = root.openWidgets.includes(identifier) ? root.openWidgets.filter(widget => widget !== identifier) : [...root.openWidgets, identifier];
        layout.applyOpenWidgetsJson(JSON.stringify(root.openWidgets));
    }

    function place(identifier: string, changes: var): void {
        root.placements = Object.assign({}, root.placements, {
            [identifier]: Object.assign({}, root.placements[identifier], changes)
        });
        layout.applyPlacementsJson(JSON.stringify(root.placements));
    }

    function setOptions(changes: var): void {
        root.settings.applyOverlayJson(JSON.stringify(Object.assign({}, root.options, changes)));
    }

    function chooseFile(mode: int, filters: list<string>, callback: var): void {
        fileDialog.fileMode = mode;
        fileDialog.nameFilters = filters;
        fileDialog.callback = callback;
        fileDialog.open();
    }

    Connections {
        target: root.settings
        function onOverlayChanged(): void {
            root.options = JSON.parse(root.settings.overlayJson());
        }
    }

    OverlayLayoutBridge {
        id: layout
    }

    FileDialog {
        id: fileDialog
        property var callback
        onAccepted: fileDialog.callback(selectedFile)
    }

    CursorFinder {
        id: finder
    }

    MemoryCleaner {
        id: cleaner
    }

    Instantiator {
        active: root.open || root.pinned || root.presence > 0
        model: {
            const remembered = Application.screens.filter(screen => screen.name === layout.screen);
            return remembered.length > 0 ? remembered : [Application.screens[0]];
        }
        onObjectRemoved: cleaner.restart()
        delegate: OverlaySurface {
            required property var modelData
            targetScreen: modelData
            overlay: root
        }
    }
}
