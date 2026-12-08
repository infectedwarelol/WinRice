import QtQuick

Item {
    id: panel

    property var cyber
    property real radius: 18
    property bool hasShadow: true
    property color surfaceColor: cyber.glassSurface

    Rectangle {
        visible: panel.hasShadow
        anchors.fill: parent
        anchors.topMargin: 5
        anchors.leftMargin: 3
        anchors.rightMargin: -3
        anchors.bottomMargin: -7
        radius: panel.radius
        color: panel.cyber.shadow
    }

    Rectangle {
        anchors.fill: parent
        radius: panel.radius
        color: panel.surfaceColor
        border.width: 1
        border.color: panel.cyber.glassHighlight
    }

    Rectangle {
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.top: parent.top
        anchors.margins: 2
        height: parent.height * 0.48
        radius: Math.max(0, panel.radius - 2)
        gradient: Gradient {
            GradientStop { position: 0.0; color: panel.cyber.glassHighlight }
            GradientStop { position: 1.0; color: "transparent" }
        }
    }
}
