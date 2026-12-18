import QtQuick
import org.kde.kirigami as Kirigami

Canvas {
    id: root

    required property var values
    required property int points
    property bool outlined: true
    property color color: Kirigami.Theme.highlightColor

    onValuesChanged: requestPaint()
    onColorChanged: requestPaint()
    onPaint: {
        const context = getContext("2d");
        context.reset();
        if (root.values.length < 2)
            return;

        const step = width / (Math.max(root.points, root.values.length) - 1);
        const left = width - step * (root.values.length - 1);
        context.beginPath();
        context.roundedRect(0, 0, width, height, Kirigami.Units.cornerRadius, Kirigami.Units.cornerRadius);
        context.clip();

        context.beginPath();
        root.values.forEach((value, index) => context.lineTo(left + index * step, height - value * height));
        if (root.outlined) {
            context.strokeStyle = root.color;
            context.lineWidth = 2;
            context.stroke();
        }
        context.lineTo(width, height);
        context.lineTo(left, height);
        context.closePath();
        context.fillStyle = Qt.alpha(root.color, 0.3);
        context.fill();
    }
}
