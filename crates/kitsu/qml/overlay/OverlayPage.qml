import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.kirigamiaddons.formcard as FormCard
import kitsu

FormCard.FormCardPage {
    id: root

    required property SettingsBridge settings
    property var overlay: JSON.parse(root.settings.overlayJson())
    property var resources: JSON.parse(root.settings.resourcesJson())

    title: qsTr("Overlay")

    function apply(changes: var): void {
        root.overlay = Object.assign({}, root.overlay, changes);
        root.settings.applyOverlayJson(JSON.stringify(root.overlay));
    }

    function applyResources(changes: var): void {
        root.resources = Object.assign({}, root.resources, changes);
        root.settings.applyResourcesJson(JSON.stringify(root.resources));
    }

    component ResourceToggle: FormCard.FormSwitchDelegate {
        required property string key
        checked: root.resources[key]
        onToggled: root.applyResources({
            [key]: checked
        })
    }

    component Toggle: FormCard.FormSwitchDelegate {
        required property string key
        checked: root.overlay[key]
        onToggled: root.apply({
            [key]: checked
        })
    }

    PathDialog {
        id: fileDialog
        nameFilters: [qsTr("Notes (*.json)")]
        onPicked: path => root.apply({
            notes_path: path
        })
    }

    FormCard.FormHeader {
        title: qsTr("Appearance")
    }

    FormCard.FormCard {
        Toggle {
            key: "darken_screen"
            text: qsTr("Darken the screen")
        }
        FormCard.FormDelegateSeparator {}
        Toggle {
            key: "show_offscreen_button"
            text: qsTr("Show the offscreen button")
        }
        FormCard.FormDelegateSeparator {}
        FormCard.FormSpinBoxDelegate {
            label: qsTr("Opacity of click-through widgets (%)")
            from: 10
            to: 100
            stepSize: 5
            value: root.overlay.clickthrough_opacity
            onValueModified: root.apply({
                clickthrough_opacity: value
            })
        }
    }

    FormCard.FormHeader {
        title: qsTr("Notes")
    }

    FormCard.FormCard {
        FormCard.FormTextFieldDelegate {
            label: qsTr("File")
            text: root.overlay.notes_path
            onEditingFinished: {
                if (text !== root.overlay.notes_path)
                    root.apply({
                        notes_path: text.trim()
                    });
            }
        }
        FormCard.FormButtonDelegate {
            text: qsTr("Choose file")
            icon.name: "document-open"
            onClicked: fileDialog.open()
        }
        FormCard.FormDelegateSeparator {}
        Toggle {
            key: "notes_tabs"
            text: qsTr("Show tabs")
        }
    }

    FormCard.FormHeader {
        title: qsTr("Crosshair")
    }

    FormCard.FormCard {
        FormCard.FormTextFieldDelegate {
            id: crosshairField
            label: qsTr("Valorant crosshair code")
            text: root.overlay.crosshair_code
            onTextEdited: root.apply({
                crosshair_code: text.trim()
            })
        }
        Rectangle {
            Layout.fillWidth: true
            Layout.margins: Kirigami.Units.largeSpacing
            implicitHeight: 8 * Kirigami.Units.gridUnit
            radius: Kirigami.Units.cornerRadius
            color: "#50606a"

            Crosshair {
                anchors.fill: parent
                code: root.overlay.crosshair_code
            }
        }
        FormCard.FormButtonDelegate {
            text: qsTr("Open editor")
            description: "vcrdb.net"
            icon.name: "internet-web-browser"
            onClicked: Qt.openUrlExternally(`https://www.vcrdb.net/builder?c=${encodeURIComponent(root.overlay.crosshair_code)}`)
        }
    }

    PathDialog {
        id: imageDialog
        onPicked: path => root.apply({
            image_path: path
        })
    }

    FormCard.FormHeader {
        title: qsTr("Floating Image")
    }

    FormCard.FormCard {
        FormCard.FormTextFieldDelegate {
            label: qsTr("Image file or link")
            text: root.overlay.image_path
            onEditingFinished: {
                if (text !== root.overlay.image_path)
                    root.apply({
                        image_path: text.trim()
                    });
            }
        }
        FormCard.FormButtonDelegate {
            text: qsTr("Choose file")
            icon.name: "document-open"
            onClicked: imageDialog.open()
        }
        FormCard.FormDelegateSeparator {}
        FormCard.FormSpinBoxDelegate {
            label: qsTr("Size (%)")
            from: 5
            to: 500
            stepSize: 5
            value: root.overlay.image_scale
            onValueModified: root.apply({
                image_scale: value
            })
        }
    }

    FormCard.FormHeader {
        title: qsTr("Media")
    }

    FormCard.FormCard {
        Toggle {
            key: "media_visualizer"
            text: qsTr("Show the audio visualizer")
        }
    }

    FpsLimitFiles {
        settings: root.settings
    }

    FormCard.FormHeader {
        title: qsTr("Resources")
    }

    FormCard.FormCard {
        ResourceToggle {
            key: "cpu"
            text: qsTr("CPU")
        }
        FormCard.FormDelegateSeparator {}
        ResourceToggle {
            key: "memory"
            text: qsTr("RAM")
        }
        FormCard.FormDelegateSeparator {}
        ResourceToggle {
            key: "swap"
            text: qsTr("Swap")
        }
        FormCard.FormDelegateSeparator {}
        ResourceToggle {
            key: "gpu"
            text: qsTr("GPU")
        }
        FormCard.FormDelegateSeparator {}
        ResourceToggle {
            key: "integrated_gpu"
            enabled: root.resources.gpu
            text: qsTr("Integrated GPU")
        }
        FormCard.FormDelegateSeparator {}
        FormCard.FormSpinBoxDelegate {
            label: qsTr("Update every (ms)")
            from: 250
            to: 10000
            stepSize: 250
            value: root.resources.interval_ms
            onValueModified: root.applyResources({
                interval_ms: value
            })
        }
        FormCard.FormDelegateSeparator {}
        FormCard.FormSpinBoxDelegate {
            label: qsTr("Points in the graph")
            from: 10
            to: 600
            stepSize: 10
            value: root.resources.history_length
            onValueModified: root.applyResources({
                history_length: value
            })
        }
    }

    ResourceFeed {
        id: feed
    }

    Repeater {
        model: [
            {
                group: "cpu",
                title: qsTr("CPU Rows")
            },
            {
                group: "memory",
                title: qsTr("RAM and Swap Rows")
            },
            {
                group: "gpu",
                title: qsTr("GPU Rows")
            }
        ]

        RowOrderCard {
            required property var modelData
            title: modelData.title
            available: JSON.parse(feed.rowLabels())[modelData.group]
            chosen: root.resources.rows[modelData.group]
            onEdited: rows => root.applyResources({
                rows: Object.assign({}, root.resources.rows, {
                    [modelData.group]: rows
                })
            })
        }
    }
}
