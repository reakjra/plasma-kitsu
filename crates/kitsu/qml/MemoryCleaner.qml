import QtQuick
import kitsu

Timer {
    id: root

    property Heap heap: Heap {}

    interval: 250
    onTriggered: {
        gc();
        root.heap.trim();
    }
}
