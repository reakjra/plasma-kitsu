import QtQuick.Dialogs
import kitsu

FileDialog {
    id: root

    signal picked(path: string)

    onAccepted: root.picked(LocalPath.of(root.selectedFile))
}
