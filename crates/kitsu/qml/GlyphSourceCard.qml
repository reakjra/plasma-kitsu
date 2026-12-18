import QtQuick
import QtQuick.Dialogs
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.kirigamiaddons.formcard as FormCard
import kitsu

ColumnLayout {
    id: root

    required property int index
    required property string name
    required property string path
    required property string prefix
    required property string layout

    signal edited(role: string, value: string)
    signal removed

    spacing: 0

    GlyphModel {
        id: inspector
    }

    PathDialog {
        id: fileDialog
        onPicked: path => root.edited("path", path)
    }

    FolderDialog {
        id: folderDialog
        onAccepted: root.edited("path", LocalPath.of(selectedFolder))
    }

    FormCard.FormHeader {
        title: root.name
        actions: [
            Kirigami.Action {
                text: qsTr("Remove")
                icon.name: "edit-delete-remove"
                onTriggered: root.removed()
            }
        ]
    }

    FormCard.FormCard {
        FormCard.FormTextFieldDelegate {
            label: qsTr("Name")
            text: root.name
            onEditingFinished: root.edited("name", text)
        }
        FormCard.FormDelegateSeparator {}
        FormCard.FormTextFieldDelegate {
            label: qsTr("File or folder")
            text: root.path
            description: inspector.describe(root.path)
            onEditingFinished: root.edited("path", text)
        }
        FormCard.FormButtonDelegate {
            text: qsTr("Choose file")
            icon.name: "document-open"
            onClicked: fileDialog.open()
        }
        FormCard.FormButtonDelegate {
            text: qsTr("Choose folder")
            icon.name: "document-open-folder"
            onClicked: folderDialog.open()
        }
        FormCard.FormDelegateSeparator {}
        FormCard.FormTextFieldDelegate {
            label: qsTr("Search prefix")
            text: root.prefix
            onEditingFinished: root.edited("prefix", text)
        }
        FormCard.FormDelegateSeparator {}
        FormCard.FormSwitchDelegate {
            text: qsTr("Show as a list")
            checked: root.layout === "list"
            onToggled: root.edited("layout", checked ? "list" : "grid")
        }
    }
}
