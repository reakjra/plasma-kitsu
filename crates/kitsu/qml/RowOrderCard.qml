pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.kirigamiaddons.formcard as FormCard

ColumnLayout {
    id: root

    required property string title
    required property var available
    required property var chosen

    signal edited(rows: var)

    function report(): void {
        const rows = [];
        for (let index = 0; index < rowModel.count; index++) {
            const entry = rowModel.get(index);
            if (entry.shown)
                rows.push(entry.row);
        }
        root.edited(rows);
    }

    function move(from: int, to: int): void {
        rowModel.move(from, to, 1);
    }

    function show(index: int, shown: bool): void {
        rowModel.setProperty(index, "shown", shown);
        root.report();
    }

    Layout.fillWidth: true
    spacing: 0

    Component.onCompleted: {
        const labels = new Map(root.available.map(entry => [entry.row, entry.label]));
        const hidden = root.available.map(entry => entry.row).filter(row => !root.chosen.includes(row));
        for (const row of [...root.chosen, ...hidden])
            rowModel.append({
                row: row,
                label: labels.get(row) ?? row,
                shown: root.chosen.includes(row)
            });
    }

    ListModel {
        id: rowModel
    }

    FormCard.FormHeader {
        title: root.title
    }

    FormCard.FormCard {
        ListView {
            id: rowList
            Layout.fillWidth: true
            implicitHeight: contentHeight
            interactive: false
            model: rowModel

            moveDisplaced: Transition {
                YAnimator {
                    duration: Kirigami.Units.longDuration
                    easing.type: Easing.InOutQuad
                }
            }

            delegate: Item {
                id: slot
                required property int index
                required property string label
                required property bool shown

                width: rowList.width
                implicitHeight: entry.implicitHeight

                QQC2.ItemDelegate {
                    id: entry
                    width: slot.width
                    hoverEnabled: false
                    down: false

                    contentItem: RowLayout {
                        spacing: Kirigami.Units.largeSpacing

                        Kirigami.ListItemDragHandle {
                            listItem: entry
                            listView: rowList
                            onMoveRequested: (oldIndex, newIndex) => root.move(oldIndex, newIndex)
                            onDropped: root.report()
                        }
                        QQC2.Label {
                            Layout.fillWidth: true
                            text: slot.label
                            opacity: slot.shown ? 1 : 0.6
                        }
                        QQC2.Switch {
                            checked: slot.shown
                            onToggled: root.show(slot.index, checked)
                        }
                    }
                }
            }
        }
    }
}
