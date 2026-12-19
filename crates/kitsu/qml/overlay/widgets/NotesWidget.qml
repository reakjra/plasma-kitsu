pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Dialogs
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.kquickcontrolsaddons as KQuickControlsAddons
import kitsu

OverlayWidget {
    id: root

    readonly property list<string> textFilters: [qsTr("Text (*.txt *.md *.markdown)"), qsTr("All files (*)")]
    property var tabs: []
    property string loadedTabs: ""
    property bool loading: false
    property bool preview: false
    property bool renaming: false
    readonly property int currentTab: Math.max(0, Math.min(root.placement.tab, root.tabs.length - 1))
    readonly property bool usable: root.tabs.length > 0

    function reload(): void {
        root.flush();
        const loaded = file.load(root.overlay.options.notes_path);
        if (loaded !== "" && loaded === root.loadedTabs)
            return;
        root.loadedTabs = loaded;
        root.tabs = loaded === "" ? [] : JSON.parse(loaded);
        root.showTab();
    }

    function showTab(): void {
        root.loading = true;
        editor.text = root.tabs[root.currentTab]?.content ?? "";
        root.loading = false;
        root.renaming = false;
    }

    function flush(): void {
        if (saveTimer.running)
            root.save();
    }

    function save(): void {
        saveTimer.stop();
        if (!root.usable)
            return;
        root.tabs[root.currentTab].content = editor.text;
        root.loadedTabs = JSON.stringify(root.tabs);
        file.save(root.loadedTabs);
    }

    function select(index: int): void {
        root.flush();
        root.set({
            tab: index
        });
        root.showTab();
        editor.forceActiveFocus();
    }

    function cycle(step: int): void {
        root.select((root.currentTab + step + root.tabs.length) % root.tabs.length);
    }

    function replaceTabs(tabs: var, index: int): void {
        root.tabs = tabs;
        root.set({
            tab: index
        });
        root.showTab();
        root.save();
    }

    function addTab(title: string, content: string): void {
        if (!root.usable)
            return;
        root.flush();
        root.replaceTabs([...root.tabs,
            {
                title: title,
                icon: "article",
                content: content
            }
        ], root.tabs.length);
        editor.forceActiveFocus();
    }

    function closeTab(index: int): void {
        if (root.tabs.length < 2)
            return;
        root.flush();
        const selected = index <= root.currentTab ? Math.max(0, root.currentTab - 1) : root.currentTab;
        root.replaceTabs(root.tabs.filter((tab, position) => position !== index), selected);
    }

    function rename(title: string): void {
        root.flush();
        root.replaceTabs(root.tabs.map((tab, position) => position === root.currentTab ? Object.assign({}, tab, {
            title: title
        }) : tab), root.currentTab);
    }

    function importFile(): void {
        root.flush();
        root.overlay.chooseFile(FileDialog.OpenFile, root.textFilters, url => {
            const text = file.importText(url);
            if (file.error === "")
                root.addTab(decodeURIComponent(url.toString().split("/").pop()).replace(/\.(txt|md|markdown)$/i, ""), text);
        });
    }

    function exportFile(): void {
        root.flush();
        root.overlay.chooseFile(FileDialog.SaveFile, root.textFilters, url => file.exportText(url, editor.text));
    }

    function handleKey(event: var): void {
        if (!(event.modifiers & Qt.ControlModifier))
            return;
        switch (event.key) {
        case Qt.Key_M:
            root.preview = !root.preview;
            break;
        case Qt.Key_S:
            root.exportFile();
            break;
        case Qt.Key_I:
            root.importFile();
            break;
        case Qt.Key_Tab:
            root.cycle(1);
            break;
        case Qt.Key_Backtab:
            root.cycle(-1);
            break;
        case Qt.Key_N:
            root.addTab(qsTr("Tab %1").arg(root.tabs.length + 1), "");
            break;
        case Qt.Key_W:
            root.closeTab(root.currentTab);
            break;
        default:
            return;
        }
        event.accepted = true;
    }

    Component.onCompleted: root.reload()
    Component.onDestruction: root.flush()

    Connections {
        target: root.overlay
        function onOpenChanged(): void {
            if (root.overlay.open)
                root.reload();
            else
                root.flush();
        }
    }

    NotesFile {
        id: file
    }

    KQuickControlsAddons.Clipboard {
        id: clipboard
    }

    Timer {
        id: saveTimer
        interval: 500
        onTriggered: root.save()
    }

    WidgetCard {
        anchors.fill: parent

        ColumnLayout {
            anchors.fill: parent
            anchors.margins: Kirigami.Units.smallSpacing
            spacing: Kirigami.Units.smallSpacing

            RowLayout {
                Layout.fillWidth: true
                visible: root.overlay.options.notes_tabs && root.usable
                spacing: Kirigami.Units.smallSpacing

                ListView {
                    Layout.fillWidth: true
                    Layout.preferredHeight: addButton.implicitHeight
                    visible: !root.renaming
                    orientation: ListView.Horizontal
                    clip: true
                    model: root.tabs
                    currentIndex: root.currentTab

                    delegate: FlatTab {
                        id: tabButton
                        required property int index
                        required property var modelData
                        height: ListView.view.height
                        text: modelData.title
                        current: root.currentTab === index
                        onClicked: root.select(index)

                        TapHandler {
                            acceptedButtons: Qt.MiddleButton
                            onTapped: root.closeTab(tabButton.index)
                        }
                    }
                }

                QQC2.TextField {
                    Layout.fillWidth: true
                    visible: root.renaming
                    onVisibleChanged: {
                        if (!visible)
                            return;
                        text = root.tabs[root.currentTab].title;
                        selectAll();
                        forceActiveFocus();
                    }
                    onAccepted: root.rename(text)
                }

                TitleButton {
                    text: qsTr("Rename tab")
                    icon.name: "document-edit"
                    checkable: true
                    checked: root.renaming
                    onToggled: root.renaming = checked
                }
                TitleButton {
                    id: addButton
                    text: qsTr("New tab")
                    icon.name: "list-add"
                    onClicked: root.addTab(qsTr("Tab %1").arg(root.tabs.length + 1), "")
                }
            }

            Flickable {
                id: page
                Layout.fillWidth: true
                Layout.fillHeight: true
                visible: root.usable && !root.preview
                clip: true
                boundsBehavior: Flickable.StopAtBounds
                QQC2.ScrollBar.vertical: ThinScrollBar {}

                Kirigami.WheelHandler {
                    target: page
                }

                QQC2.TextArea.flickable: QQC2.TextArea {
                    id: editor

                    function bullets(): var {
                        let start = 0;
                        return editor.text.split("\n").reduce((found, line) => {
                            const content = line.match(/^\s*-\s+(.*\S)\s*$/)?.[1];
                            if (content !== undefined)
                                found.push({
                                    content: content,
                                    start: start,
                                    end: start + line.length
                                });
                            start += line.length + 1;
                            return found;
                        }, []);
                    }

                    background: null
                    textFormat: TextEdit.PlainText
                    wrapMode: TextEdit.Wrap
                    selectByMouse: true
                    persistentSelection: true
                    rightPadding: 2 * Kirigami.Units.gridUnit
                    placeholderText: qsTr("Write something here...\nLines starting with '-' get a copy button")
                    onTextChanged: {
                        if (!root.loading)
                            saveTimer.restart();
                    }
                    Keys.onPressed: event => root.handleKey(event)

                    Repeater {
                        model: editor.bullets()

                        QQC2.ToolButton {
                            id: copyButton
                            required property var modelData
                            readonly property rect line: {
                                editor.width;
                                editor.contentHeight;
                                return editor.positionToRectangle(Math.min(modelData.start, editor.length));
                            }
                            readonly property bool edited: editor.activeFocus && editor.selectionEnd >= modelData.start && editor.selectionStart <= modelData.end

                            x: editor.width - width - Kirigami.Units.largeSpacing
                            y: line.y + (line.height - height) / 2
                            width: Kirigami.Units.iconSizes.smallMedium
                            height: width
                            visible: !edited
                            focusPolicy: Qt.NoFocus
                            display: QQC2.AbstractButton.IconOnly
                            text: qsTr("Copy")
                            icon.name: copiedTimer.running ? "dialog-ok-apply" : "edit-copy"
                            icon.width: Kirigami.Units.iconSizes.small
                            icon.height: Kirigami.Units.iconSizes.small
                            onClicked: {
                                clipboard.content = modelData.content;
                                copiedTimer.restart();
                            }

                            Timer {
                                id: copiedTimer
                                interval: 700
                            }
                        }
                    }
                }
            }

            Flickable {
                id: previewPage
                Layout.fillWidth: true
                Layout.fillHeight: true
                visible: root.usable && root.preview
                clip: true
                boundsBehavior: Flickable.StopAtBounds
                contentHeight: rendered.implicitHeight
                QQC2.ScrollBar.vertical: ThinScrollBar {}
                onVisibleChanged: (visible ? previewPage : editor).forceActiveFocus()
                Keys.onPressed: event => root.handleKey(event)

                Kirigami.WheelHandler {
                    target: previewPage
                }

                QQC2.Label {
                    id: rendered
                    width: previewPage.width
                    padding: Kirigami.Units.largeSpacing
                    text: root.preview ? editor.text : ""
                    textFormat: Text.MarkdownText
                    wrapMode: Text.Wrap
                    onLinkActivated: link => Qt.openUrlExternally(link)
                }
            }

            Kirigami.PlaceholderMessage {
                Layout.fillWidth: true
                Layout.fillHeight: true
                visible: !root.usable
                icon.name: "dialog-error"
                text: qsTr("Cannot open your notes")
                explanation: file.error
            }

            RowLayout {
                Layout.fillWidth: true
                visible: root.usable

                TitleButton {
                    text: qsTr("Ctrl+M: Toggle preview\nCtrl+S: Save note as\nCtrl+I: Import note\nCtrl+Tab: Next tab\nCtrl+Shift+Tab: Previous tab\nCtrl+N: New tab\nCtrl+W: Close tab")
                    icon.name: "help-contextual"
                    icon.width: Kirigami.Units.iconSizes.small
                    icon.height: Kirigami.Units.iconSizes.small
                }
                QQC2.Label {
                    Layout.fillWidth: true
                    text: root.preview ? qsTr("Preview") : qsTr("Edit")
                    opacity: 0.7
                }
                QQC2.Label {
                    Layout.maximumWidth: root.width * 0.7
                    text: file.error !== "" ? file.error : saveTimer.running ? qsTr("Saving...") : qsTr("Saved")
                    color: file.error !== "" ? Kirigami.Theme.negativeTextColor : Kirigami.Theme.textColor
                    elide: Text.ElideRight
                    opacity: 0.7
                }
            }
        }
    }
}
