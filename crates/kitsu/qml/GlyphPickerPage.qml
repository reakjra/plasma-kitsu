import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.kirigamiaddons.formcard as FormCard
import kitsu

FormCard.FormCardPage {
    id: root

    required property SettingsBridge settings

    title: qsTr("Glyph Picker")

    function saveSources(): void {
        const sources = [];
        for (let row = 0; row < sourceModel.count; row++) {
            const source = sourceModel.get(row);
            sources.push({
                name: source.name,
                path: source.path,
                prefix: source.prefix,
                layout: source.layout
            });
        }
        root.settings.applyGlyphSourcesJson(JSON.stringify(sources));
    }

    Component.onCompleted: {
        for (const source of JSON.parse(root.settings.glyphSourcesJson()))
            sourceModel.append(source);
    }

    ListModel {
        id: sourceModel
    }

    FormCard.FormHeader {
        title: qsTr("Window")
    }

    FormCard.FormCard {
        FormCard.FormSpinBoxDelegate {
            label: qsTr("Width")
            from: 240
            to: 1600
            stepSize: 20
            value: root.settings.pickerWidth
            onValueModified: root.settings.applyPickerWidth(value)
        }
        FormCard.FormDelegateSeparator {}
        FormCard.FormSpinBoxDelegate {
            label: qsTr("Height")
            from: 200
            to: 1200
            stepSize: 20
            value: root.settings.pickerHeight
            onValueModified: root.settings.applyPickerHeight(value)
        }
        FormCard.FormDelegateSeparator {}
        FormCard.FormSpinBoxDelegate {
            label: qsTr("Glyph size (%)")
            from: 50
            to: 300
            stepSize: 5
            value: root.settings.pickerScale
            onValueModified: root.settings.applyPickerScale(value)
        }
    }

    FormCard.FormHeader {
        title: qsTr("Behavior")
    }

    FormCard.FormCard {
        FormCard.FormSwitchDelegate {
            text: qsTr("Open at the cursor")
            checked: root.settings.followCursor
            onToggled: root.settings.applyFollowCursor(checked)
        }
        FormCard.FormDelegateSeparator {}
        FormCard.FormSwitchDelegate {
            text: qsTr("Close after picking")
            checked: root.settings.closeAfterPick
            onToggled: root.settings.applyCloseAfterPick(checked)
        }
    }

    Repeater {
        model: sourceModel

        GlyphSourceCard {
            Layout.fillWidth: true
            onEdited: (role, value) => {
                sourceModel.setProperty(index, role, value);
                root.saveSources();
            }
            onRemoved: {
                sourceModel.remove(index);
                root.saveSources();
            }
        }
    }

    FormCard.FormCard {
        Layout.topMargin: Kirigami.Units.largeSpacing

        FormCard.FormButtonDelegate {
            text: qsTr("Add source")
            icon.name: "list-add"
            onClicked: {
                sourceModel.append({
                    name: qsTr("New source"),
                    path: "",
                    prefix: "",
                    layout: "grid"
                });
                root.saveSources();
            }
        }
    }
}
