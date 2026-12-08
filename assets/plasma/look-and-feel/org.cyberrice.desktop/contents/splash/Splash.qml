import QtQuick

Rectangle {
    id: root

    property int stage

    color: theme.background

    CyberTheme { id: theme }

    Column {
        anchors.centerIn: parent
        spacing: 18

        Rectangle {
            anchors.horizontalCenter: parent.horizontalCenter
            width: 120
            height: 120
            radius: width / 2
            border.width: 3
            border.color: theme.glassHighlight
            gradient: Gradient {
                GradientStop { position: 0.0; color: theme.accentCyan }
                GradientStop { position: 1.0; color: theme.accentBlue }
            }

            Text {
                anchors.centerIn: parent
                text: "两千"
                color: theme.onAccent
                font.family: theme.fontCjk
                font.pixelSize: 36
                font.bold: true
            }
        }

        Text {
            anchors.horizontalCenter: parent.horizontalCenter
            text: "CYBERRICE · 2000"
            color: theme.accentLavender
            font.family: theme.fontUi
            font.pixelSize: 14
            font.bold: true
            font.letterSpacing: 4
        }

        Rectangle {
            anchors.horizontalCenter: parent.horizontalCenter
            width: 220
            height: 8
            radius: 4
            color: theme.glassSurface
            border.width: 1
            border.color: theme.glassHighlight

            Rectangle {
                height: parent.height
                radius: 4
                width: parent.width * Math.min(1, root.stage / 6)
                gradient: Gradient {
                    orientation: Gradient.Horizontal
                    GradientStop { position: 0.0; color: theme.accentCyan }
                    GradientStop { position: 1.0; color: theme.accentBlue }
                }

                Behavior on width { NumberAnimation { duration: 300 } }
            }
        }
    }
}
