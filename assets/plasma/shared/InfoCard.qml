import QtQuick

Rectangle {
    id: card

    property var cyber
    property string title
    property string subtitle
    default property alias content: body.data

    radius: 10
    color: cyber.glassSurface
    border.width: 1
    border.color: cyber.glassHighlight

    Row {
        id: heading
        x: 9
        y: 6
        spacing: 5

        Text {
            text: card.title
            color: card.cyber.accentLavender
            font.family: card.cyber.fontCjk
            font.pixelSize: 10
            font.bold: true
            font.capitalization: Font.SmallCaps
            font.letterSpacing: 1
        }

        Text {
            visible: card.subtitle.length > 0
            text: card.subtitle
            color: card.cyber.accentLavender
            font.family: card.cyber.fontUi
            font.pixelSize: 10
            font.bold: true
            font.capitalization: Font.SmallCaps
            font.letterSpacing: 1
        }
    }

    Item {
        id: body
        anchors.top: heading.bottom
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.bottom: parent.bottom
        anchors.margins: 9
        anchors.topMargin: 5
    }
}
