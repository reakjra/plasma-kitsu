pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.kirigamiaddons.formcard as FormCard
import kitsu

ColumnLayout {
    id: root

    required property SettingsBridge settings

    function save(): void {
        const files = [];
        for (let row = 0; row < fileModel.count; row++) {
            const file = fileModel.get(row);
            files.push({
                path: file.path,
                key: file.key
            });
        }
        root.settings.applyFpsLimiterJson(JSON.stringify({
            files: files
        }));
    }

    function add(path: string): void {
        fileModel.append({
            path: path,
            key: "fps_limit"
        });
        root.save();
    }

    function edit(index: int, role: string, value: string): void {
        fileModel.setProperty(index, role, value.trim());
        root.save();
    }

    function remove(index: int): void {
        fileModel.remove(index);
        root.save();
    }

    Layout.fillWidth: true
    spacing: 0

    Component.onCompleted: {
        for (const file of JSON.parse(root.settings.fpsLimiterJson()).files)
            fileModel.append(file);
    }

    ListModel {
        id: fileModel
    }

    FpsLimit {
        id: limiter
    }

    PathDialog {
        id: addDialog
        onPicked: path => root.add(path)
    }

    FormCard.FormHeader {
        title: qsTr("FPS Limiter")
    }

    Repeater {
        model: fileModel

        FormCard.FormCard {
            id: card
            required property int index
            required property string path
            required property string key

            Layout.bottomMargin: Kirigami.Units.largeSpacing

            FormCard.FormTextFieldDelegate {
                label: qsTr("File")
                text: card.path
                description: limiter.describe(card.path, card.key)
                onEditingFinished: root.edit(card.index, "path", text)
            }
            FormCard.FormDelegateSeparator {}
            FormCard.FormTextFieldDelegate {
                label: qsTr("Setting to change")
                text: card.key
                onEditingFinished: root.edit(card.index, "key", text)
            }
            FormCard.FormDelegateSeparator {}
            FormCard.FormButtonDelegate {
                text: qsTr("Remove")
                icon.name: "edit-delete-remove"
                onClicked: root.remove(card.index)
            }
        }
    }

    FormCard.FormCard {
        FormCard.FormButtonDelegate {
            text: qsTr("Add file")
            icon.name: "list-add"
            onClicked: addDialog.open()
        }
    }
}
