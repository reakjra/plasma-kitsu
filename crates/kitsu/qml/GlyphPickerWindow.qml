import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.layershell as LayerShell
import kitsu

OverlayWindow {
    id: root

    required property GlyphPicker picker
    readonly property SettingsBridge settings: root.picker.settings
    readonly property bool atCursor: root.picker.cursorFound && root.settings.followCursor

    visible: true
    onFrameSwapped: root.picker.surfaceReady = true
    Component.onDestruction: root.picker.surfaceReady = false
    inputAreas: root.picker.open ? null : []
    keyboard: root.picker.open ? LayerShell.Window.KeyboardInteractivityExclusive : LayerShell.Window.KeyboardInteractivityNone

    MouseArea {
        anchors.fill: parent
        onClicked: root.picker.close()
    }

    Loader {
        id: surface

        readonly property int margin: Kirigami.Units.largeSpacing

        function placed(cursor: real, size: real, room: real): real {
            const wanted = root.atCursor ? cursor : (room - size) / 2;
            return Math.round(Math.max(surface.margin, Math.min(wanted, room - size - surface.margin)));
        }

        width: Math.min(root.settings.pickerWidth, root.width - 2 * surface.margin)
        height: Math.min(root.settings.pickerHeight, root.height - 2 * surface.margin)
        x: surface.placed(root.picker.anchorPoint.x, surface.width, root.width)
        y: surface.placed(root.picker.anchorPoint.y, surface.height, root.height)

        sourceComponent: FloatingPanel {
            id: card

            readonly property var sources: JSON.parse(root.settings.glyphSourcesJson())

            function refresh(): void {
                glyphs.search(searchField.text);
                grid.currentIndex = 0;
                grid.positionViewAtBeginning();
            }

            opacity: root.picker.presence

            Component.onCompleted: {
                glyphs.load(root.settings.glyphSourcesJson());
                card.refresh();
                searchField.forceActiveFocus();
            }

            GlyphModel {
                id: glyphs
            }

            ThinScrollBar {
                id: scrollBar
                anchors.right: parent.right
                width: content.anchors.margins
                y: content.y + grid.y
                height: grid.height
            }

            ColumnLayout {
                id: content
                anchors.fill: parent
                anchors.margins: Kirigami.Units.largeSpacing
                spacing: Kirigami.Units.smallSpacing

                Kirigami.SearchField {
                    id: searchField
                    Layout.fillWidth: true
                    autoAccept: false
                    placeholderText: card.sources.map((source, index) => index === 0 ? source.name : `${source.prefix} ${source.name.toLowerCase()}`).join(", ")
                    onTextChanged: card.refresh()
                    onAccepted: root.picker.pick(glyphs.textAt(grid.currentIndex))
                    Keys.onEscapePressed: root.picker.close()
                    Keys.onDownPressed: grid.forceActiveFocus()
                }

                GlyphGrid {
                    id: grid
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    model: glyphs
                    scrollBar: scrollBar
                    listLayout: glyphs.listLayout
                    glyphSize: Math.round(Kirigami.Units.gridUnit * 1.3 * root.settings.pickerScale / 100)
                    onChosen: glyph => root.picker.pick(glyph)
                    onDismissed: root.picker.close()
                    onTopEdgeReached: searchField.forceActiveFocus()
                    onErased: {
                        searchField.forceActiveFocus();
                        searchField.text = searchField.text.slice(0, -1);
                    }
                    onTyped: text => {
                        searchField.forceActiveFocus();
                        searchField.text += text;
                    }

                    Kirigami.PlaceholderMessage {
                        anchors.centerIn: parent
                        width: parent.width - 2 * Kirigami.Units.gridUnit
                        visible: grid.count === 0
                        text: glyphs.error === "" ? qsTr("No matches") : qsTr("Cannot read this source")
                        explanation: glyphs.error
                    }
                }
            }
        }
    }
}
