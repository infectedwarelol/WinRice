import QtQuick

Item {
    id: button

    property var cyber
    property string label
    property string caption
    property string fontFamily: cyber.fontCjk
    property bool isActive: false
    property bool isRound: true
    signal clicked()

    implicitWidth: 36
    implicitHeight: 36
    scale: pointer.pressed ? 0.93 : 1.0

    Behavior on scale { NumberAnimation { duration: 90 } }

    Rectangle {
        anchors.fill: parent
        anchors.topMargin: 2
        anchors.bottomMargin: -3
        radius: button.isRound ? width / 2 : height / 2
        color: button.cyber.shadow
    }

    Rectangle {
        id: body
        anchors.fill: parent
        radius: button.isRound ? width / 2 : height / 2
        border.width: 1
        border.color: button.cyber.glassHighlight
        gradient: Gradient {
            GradientStop { position: 0.0; color: button.isActive || pointer.containsMouse ? button.cyber.accentCyan : Qt.lighter(button.cyber.accentBlue, 1.25) }
            GradientStop { position: 1.0; color: button.cyber.accentBlue }
        }
    }

    Rectangle {
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.top: parent.top
        anchors.topMargin: 2
        width: parent.width * 0.72
        height: parent.height * 0.42
        radius: height / 2
        gradient: Gradient {
            GradientStop { position: 0.0; color: button.cyber.glassHighlight }
            GradientStop { position: 1.0; color: "transparent" }
        }
    }

    Text {
        anchors.centerIn: parent
        text: button.label
        color: button.cyber.onAccent
        font.family: button.fontFamily
        font.bold: true
        font.pixelSize: Math.max(8, Math.min(button.width, button.height) * 0.4)
    }

    Text {
        visible: button.caption.length > 0
        anchors.top: parent.bottom
        anchors.topMargin: 3
        anchors.horizontalCenter: parent.horizontalCenter
        text: button.caption
        color: button.cyber.mutedText
        font.family: button.cyber.fontUi
        font.pixelSize: 9
    }

    MouseArea {
        id: pointer
        anchors.fill: parent
        hoverEnabled: true
        cursorShape: Qt.PointingHandCursor
        onClicked: button.clicked()
    }
}
