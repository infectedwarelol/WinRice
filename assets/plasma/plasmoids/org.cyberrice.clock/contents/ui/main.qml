import QtQuick
import QtQuick.Layouts
import org.kde.plasma.plasmoid
import org.kde.plasma.core as PlasmaCore
import "ChineseDate.js" as ChineseDate

PlasmoidItem {
    id: root

    readonly property real designWidth: 340
    readonly property real designHeight: 200
    property date now: new Date()
    readonly property bool isTwentyFourHour: Plasmoid.configuration.isTwentyFourHour
    readonly property bool isPinyinVisible: Plasmoid.configuration.isPinyinVisible
    readonly property int displayHour: isTwentyFourHour ? now.getHours() : ((now.getHours() + 11) % 12) + 1
    readonly property var period: ChineseDate.periodOf(now)

    preferredRepresentation: fullRepresentation
    Plasmoid.backgroundHints: PlasmaCore.Types.NoBackground

    CyberTheme { id: theme }

    Timer {
        interval: 1000
        running: true
        repeat: true
        triggeredOnStart: true
        onTriggered: root.now = new Date()
    }

    fullRepresentation: Item {
        Layout.preferredWidth: root.designWidth
        Layout.preferredHeight: root.designHeight
        Layout.minimumWidth: root.designWidth / 2
        Layout.minimumHeight: root.designHeight / 2

        Item {
            id: face
            width: root.designWidth
            height: root.designHeight
            anchors.centerIn: parent
            scale: Math.min(parent.width / width, parent.height / height)

            GlassPanel {
                anchors.fill: parent
                cyber: theme
                radius: 24
            }

            Text {
                x: 18
                y: 9
                text: "时钟 · CHRONO·2000"
                color: theme.accentLavender
                font.family: theme.fontCjk
                font.pixelSize: 10
                font.bold: true
                font.letterSpacing: 1.5
            }

            Rectangle {
                id: lcd
                x: 16
                y: 28
                width: 252
                height: 104
                radius: 14
                color: theme.lcd
                border.width: 1
                border.color: theme.glassHighlight

                Rectangle {
                    anchors.left: parent.left
                    anchors.right: parent.right
                    anchors.top: parent.top
                    anchors.margins: 1
                    height: 18
                    radius: 13
                    gradient: Gradient {
                        GradientStop { position: 0.0; color: theme.shadow }
                        GradientStop { position: 1.0; color: "transparent" }
                    }
                }

                Row {
                    id: digits
                    anchors.verticalCenter: parent.verticalCenter
                    anchors.left: parent.left
                    anchors.leftMargin: 16
                    spacing: 7

                    SevenSegmentDigit {
                        width: 38
                        height: 70
                        value: Math.floor(root.displayHour / 10)
                        litColor: theme.accentCyan
                        ghostColor: Qt.rgba(theme.accentCyan.r, theme.accentCyan.g, theme.accentCyan.b, 0.08)
                        opacity: !root.isTwentyFourHour && root.displayHour < 10 ? 0.0 : 1.0
                    }
                    SevenSegmentDigit {
                        width: 38
                        height: 70
                        value: root.displayHour % 10
                        litColor: theme.accentCyan
                        ghostColor: Qt.rgba(theme.accentCyan.r, theme.accentCyan.g, theme.accentCyan.b, 0.08)
                    }
                    Column {
                        anchors.verticalCenter: parent.verticalCenter
                        spacing: 18
                        opacity: root.now.getSeconds() % 2 === 0 ? 1.0 : 0.25
                        Repeater {
                            model: 2
                            Rectangle {
                                width: 7
                                height: 7
                                radius: 3.5
                                color: theme.accentCyan
                            }
                        }
                    }
                    SevenSegmentDigit {
                        width: 38
                        height: 70
                        value: Math.floor(root.now.getMinutes() / 10)
                        litColor: theme.accentCyan
                        ghostColor: Qt.rgba(theme.accentCyan.r, theme.accentCyan.g, theme.accentCyan.b, 0.08)
                    }
                    SevenSegmentDigit {
                        width: 38
                        height: 70
                        value: root.now.getMinutes() % 10
                        litColor: theme.accentCyan
                        ghostColor: Qt.rgba(theme.accentCyan.r, theme.accentCyan.g, theme.accentCyan.b, 0.08)
                    }
                }

                Text {
                    visible: !root.isTwentyFourHour
                    anchors.right: parent.right
                    anchors.top: parent.top
                    anchors.margins: 12
                    text: root.now.getHours() < 12 ? "AM" : "PM"
                    color: theme.accentCyan
                    font.family: theme.fontMono
                    font.pixelSize: 11
                    font.bold: true
                }

                Row {
                    anchors.right: parent.right
                    anchors.bottom: parent.bottom
                    anchors.margins: 14
                    spacing: 3

                    SevenSegmentDigit {
                        width: 15
                        height: 26
                        value: Math.floor(root.now.getSeconds() / 10)
                        litColor: theme.accentCyan
                        ghostColor: Qt.rgba(theme.accentCyan.r, theme.accentCyan.g, theme.accentCyan.b, 0.08)
                    }
                    SevenSegmentDigit {
                        width: 15
                        height: 26
                        value: root.now.getSeconds() % 10
                        litColor: theme.accentCyan
                        ghostColor: Qt.rgba(theme.accentCyan.r, theme.accentCyan.g, theme.accentCyan.b, 0.08)
                    }
                }
            }

            Column {
                x: 282
                y: 34
                spacing: 16

                GlossyButton {
                    width: 42
                    height: 42
                    cyber: theme
                    label: "拼"
                    isActive: root.isPinyinVisible
                    onClicked: Plasmoid.configuration.isPinyinVisible = !root.isPinyinVisible
                }

                GlossyButton {
                    width: 42
                    height: 42
                    cyber: theme
                    label: root.isTwentyFourHour ? "24" : "12"
                    fontFamily: theme.fontMono
                    isActive: root.isTwentyFourHour
                    onClicked: Plasmoid.configuration.isTwentyFourHour = !root.isTwentyFourHour
                }
            }

            Row {
                x: 16
                y: 142
                spacing: 8

                Repeater {
                    model: [
                        { hanzi: ChineseDate.weekdayHanzi(root.now), pinyin: ChineseDate.weekdayPinyinOf(root.now) },
                        { hanzi: ChineseDate.dateHanzi(root.now), pinyin: ChineseDate.datePinyin(root.now) },
                        { hanzi: root.period.hanzi, pinyin: root.period.pinyin }
                    ]

                    Rectangle {
                        width: 97
                        height: 46
                        radius: 10
                        color: theme.glassSurface
                        border.width: 1
                        border.color: theme.glassHighlight

                        Column {
                            anchors.centerIn: parent
                            spacing: 1

                            Text {
                                anchors.horizontalCenter: parent.horizontalCenter
                                text: modelData.hanzi
                                color: theme.text
                                font.family: theme.fontCjk
                                font.pixelSize: 15
                                font.bold: true
                            }

                            Text {
                                visible: root.isPinyinVisible
                                anchors.horizontalCenter: parent.horizontalCenter
                                text: modelData.pinyin
                                color: theme.mutedText
                                font.family: theme.fontUi
                                font.pixelSize: 9
                            }
                        }
                    }
                }
            }
        }
    }
}
