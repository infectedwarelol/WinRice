import QtQuick

Item {
    id: digit

    property int value: 0
    property color litColor
    property color ghostColor
    readonly property real thickness: width * 0.17
    readonly property real gap: thickness * 0.18
    readonly property var segmentMap: [
        [1, 1, 1, 1, 1, 1, 0],
        [0, 1, 1, 0, 0, 0, 0],
        [1, 1, 0, 1, 1, 0, 1],
        [1, 1, 1, 1, 0, 0, 1],
        [0, 1, 1, 0, 0, 1, 1],
        [1, 0, 1, 1, 0, 1, 1],
        [1, 0, 1, 1, 1, 1, 1],
        [1, 1, 1, 0, 0, 0, 0],
        [1, 1, 1, 1, 1, 1, 1],
        [1, 1, 1, 1, 0, 1, 1]
    ]
    readonly property var lit: segmentMap[Math.max(0, Math.min(9, value))]

    implicitWidth: 34
    implicitHeight: 60

    Repeater {
        model: 7

        Rectangle {
            readonly property bool isHorizontal: index === 0 || index === 3 || index === 6
            readonly property bool isRightSide: index === 1 || index === 2
            readonly property bool isUpperHalf: index === 1 || index === 5

            x: isHorizontal ? digit.thickness / 2 + digit.gap : (isRightSide ? digit.width - digit.thickness : 0)
            y: index === 0 ? 0
                : index === 3 ? digit.height - digit.thickness
                : index === 6 ? (digit.height - digit.thickness) / 2
                : isUpperHalf ? digit.thickness / 2 + digit.gap
                : digit.height / 2 + digit.gap
            width: isHorizontal ? digit.width - digit.thickness - digit.gap * 2 : digit.thickness
            height: isHorizontal ? digit.thickness : digit.height / 2 - digit.thickness / 2 - digit.gap * 2
            radius: digit.thickness / 2
            color: digit.lit[index] === 1 ? digit.litColor : digit.ghostColor
        }
    }
}
