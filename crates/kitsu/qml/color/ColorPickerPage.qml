import QtQuick
import org.kde.kirigamiaddons.formcard as FormCard
import kitsu

FormCard.FormCardPage {
    id: root

    required property SettingsBridge settings
    property var picker: JSON.parse(root.settings.colorPickerJson())

    title: qsTr("Color Picker")

    function apply(changes: var): void {
        root.picker = Object.assign({}, root.picker, changes);
        root.settings.applyColorPickerJson(JSON.stringify(root.picker));
    }

    ScreenColors {
        id: screenColors
    }

    FormCard.FormHeader {
        title: qsTr("Copied Text")
    }

    FormCard.FormCard {
        FormCard.FormComboBoxDelegate {
            text: qsTr("Format")
            textRole: "text"
            valueRole: "value"
            model: [
                {
                    text: qsTr("Hex"),
                    value: "hex"
                },
                {
                    text: qsTr("RGB"),
                    value: "rgb"
                },
                {
                    text: qsTr("HSL"),
                    value: "hsl"
                },
                {
                    text: qsTr("HSV"),
                    value: "hsv"
                },
                {
                    text: qsTr("CMYK"),
                    value: "cmyk"
                }
            ]
            currentIndex: model.findIndex(option => option.value === root.picker.format)
            onActivated: index => root.apply({
                format: model[index].value,
                template: ""
            })
        }
        FormCard.FormDelegateSeparator {}
        FormCard.FormTextFieldDelegate {
            label: qsTr("Template")
            placeholderText: "{0} {1} {2}"
            text: root.picker.template
            onEditingFinished: {
                if (text !== root.picker.template)
                    root.apply({
                        template: text.trim()
                    });
            }
        }
        FormCard.FormDelegateSeparator {
            visible: lowercaseSwitch.visible
        }
        FormCard.FormSwitchDelegate {
            id: lowercaseSwitch
            visible: root.picker.format === "hex"
            text: qsTr("Lowercase")
            checked: root.picker.lowercase
            onToggled: root.apply({
                lowercase: checked
            })
        }
        FormCard.FormDelegateSeparator {}
        FormCard.FormTextDelegate {
            text: qsTr("Example")
            description: screenColors.example(JSON.stringify(root.picker))
        }
    }

    FormCard.FormHeader {
        title: qsTr("Lens")
    }

    FormCard.FormCard {
        FormCard.FormSpinBoxDelegate {
            label: qsTr("Zoom")
            from: 2
            to: 40
            value: root.picker.zoom
            onValueModified: root.apply({
                zoom: value
            })
        }
        FormCard.FormDelegateSeparator {}
        FormCard.FormSpinBoxDelegate {
            label: qsTr("Size")
            from: 100
            to: 600
            stepSize: 20
            value: root.picker.lens_size
            onValueModified: root.apply({
                lens_size: value
            })
        }
    }

    FormCard.FormHeader {
        title: qsTr("Behavior")
    }

    FormCard.FormCard {
        FormCard.FormSwitchDelegate {
            text: qsTr("Notify after picking")
            checked: root.picker.notify
            onToggled: root.apply({
                notify: checked
            })
        }
    }
}
