import QtQuick
import org.kde.kirigami as Kirigami
import org.kde.kirigamiaddons.formcard as FormCard
import kitsu

FormCard.FormCardPage {
    id: root

    required property SettingsBridge settings
    required property ApiKeyring keyring
    property var translator: JSON.parse(root.settings.translatorJson())

    title: qsTr("Screen Translator")

    function apply(changes: var): void {
        root.translator = Object.assign({}, root.translator, changes);
        root.settings.applyTranslatorJson(JSON.stringify(root.translator));
    }

    Component.onCompleted: root.keyring.load()

    component Choice: FormCard.FormComboBoxDelegate {
        required property string key
        textRole: "text"
        valueRole: "value"
        currentIndex: model.findIndex(option => option.value === root.translator[key])
        onActivated: index => root.apply({
            [key]: model[index].value
        })
    }

    component Field: FormCard.FormTextFieldDelegate {
        required property string key
        text: root.translator[key]
        onEditingFinished: {
            if (text !== root.translator[key])
                root.apply({
                    [key]: text.trim()
                });
        }
    }

    FormCard.FormHeader {
        title: qsTr("Text Recognition")
    }

    FormCard.FormCard {
        Choice {
            key: "ocr_backend"
            text: qsTr("Recognize text with")
            model: [
                {
                    text: qsTr("Google Vision"),
                    value: "google"
                },
                {
                    text: qsTr("Tesseract (local)"),
                    value: "tesseract"
                }
            ]
        }
        FormCard.FormDelegateSeparator {}
        Field {
            key: "source_language"
            label: qsTr("Language on screen")
            placeholderText: "auto"
        }
        FormCard.FormDelegateSeparator {
            visible: preprocessSwitch.visible
        }
        FormCard.FormSwitchDelegate {
            id: preprocessSwitch
            visible: root.translator.ocr_backend === "tesseract"
            text: qsTr("Sharpen the image first")
            checked: root.translator.preprocess
            onToggled: root.apply({
                preprocess: checked
            })
        }
    }

    FormCard.FormHeader {
        title: qsTr("Translation")
    }

    FormCard.FormCard {
        Choice {
            key: "engine"
            text: qsTr("Translate with")
            model: [
                {
                    text: qsTr("DeepL"),
                    value: "deepl"
                },
                {
                    text: qsTr("translate-shell"),
                    value: "trans"
                }
            ]
        }
        FormCard.FormDelegateSeparator {}
        Field {
            key: "target_language"
            label: qsTr("Translate to")
        }
        FormCard.FormDelegateSeparator {
            visible: transEngineField.visible
        }
        Field {
            id: transEngineField
            key: "trans_engine"
            visible: root.translator.engine === "trans"
            label: qsTr("translate-shell engine")
        }
        FormCard.FormDelegateSeparator {}
        FormCard.FormSpinBoxDelegate {
            label: qsTr("Box opacity (%)")
            from: 0
            to: 100
            stepSize: 5
            value: root.translator.box_opacity
            onValueModified: root.apply({
                box_opacity: value
            })
        }
    }

    FormCard.FormHeader {
        title: qsTr("API Keys")
    }

    FormCard.FormCard {
        FormCard.FormPasswordFieldDelegate {
            label: qsTr("Google Vision")
            text: root.keyring.googleVision
            onEditingFinished: root.keyring.storeGoogleVision(text)
        }
        FormCard.FormDelegateSeparator {}
        FormCard.FormPasswordFieldDelegate {
            label: qsTr("DeepL")
            text: root.keyring.deepl
            onEditingFinished: root.keyring.storeDeepl(text)
        }
        FormCard.FormDelegateSeparator {}
        Field {
            key: "keyring_application"
            label: qsTr("Keyring entry")
            statusMessage: root.keyring.error
            status: Kirigami.MessageType.Error
            onEditingFinished: root.keyring.load()
        }
    }
}
