import QtQuick
import QtQuick.Layouts
import org.kde.plasma.plasmoid
import org.kde.plasma.core as PlasmaCore
import org.kde.plasma.plasma5support as P5Support
import org.kde.plasma.private.mpris as Mpris
import "ChineseDate.js" as ChineseDate
import "Words.js" as Words

PlasmoidItem {
    id: root

    readonly property real designWidth: 920
    readonly property real designHeight: 400
    property date now: new Date()
    property var stats: ({})
    property int wordIndex: Words.dayIndex(new Date())
    property int launchCount: 0
    readonly property var word: Words.wordAt(wordIndex)
    readonly property var period: ChineseDate.periodOf(now)
    readonly property var player: mpris.currentPlayer
    readonly property bool hasPlayer: player !== null && player !== undefined && player.track.length > 0
    readonly property string statsCommand: theme.helperCommand + " stats"

    preferredRepresentation: fullRepresentation
    Plasmoid.backgroundHints: PlasmaCore.Types.NoBackground

    function launchShell() {
        launchCount += 1;
        runner.connectSource("konsole --profile CyberRice.profile #" + launchCount);
    }

    function toggleMode() {
        launchCount += 1;
        runner.connectSource(theme.helperCommand + " mode " + (theme.isDarkMode ? "light" : "dark") + " #" + launchCount);
    }

    function statValue(key, fallback) {
        return stats[key] !== undefined && stats[key] !== null ? stats[key] : fallback;
    }

    CyberTheme { id: theme }

    Mpris.Mpris2Model { id: mpris }

    P5Support.DataSource {
        id: statsSource
        engine: "executable"
        connectedSources: []
        onNewData: (source, data) => {
            disconnectSource(source);
            try {
                root.stats = JSON.parse(data["stdout"]);
            } catch (error) {
                root.stats = {};
            }
        }
    }

    P5Support.DataSource {
        id: runner
        engine: "executable"
        connectedSources: []
        onNewData: (source, data) => disconnectSource(source)
    }

    Timer {
        interval: 1000
        running: true
        repeat: true
        triggeredOnStart: true
        onTriggered: root.now = new Date()
    }

    Timer {
        interval: 10000
        running: true
        repeat: true
        triggeredOnStart: true
        onTriggered: statsSource.connectSource(root.statsCommand)
    }

    fullRepresentation: Item {
        Layout.preferredWidth: root.designWidth
        Layout.preferredHeight: root.designHeight
        Layout.minimumWidth: root.designWidth / 3
        Layout.minimumHeight: root.designHeight / 3

        Item {
            id: device
            width: root.designWidth
            height: root.designHeight
            anchors.centerIn: parent
            scale: Math.min(parent.width / width, parent.height / height)
            focus: true

            Keys.onReturnPressed: root.launchShell()
            Keys.onEnterPressed: root.launchShell()
            Keys.onLeftPressed: root.wordIndex -= 1
            Keys.onRightPressed: root.wordIndex += 1

            MouseArea {
                anchors.fill: parent
                onPressed: mouse => {
                    device.forceActiveFocus();
                    mouse.accepted = false;
                }
            }

            GlassPanel {
                anchors.fill: parent
                cyber: theme
                radius: 110
            }

            Text {
                anchors.horizontalCenter: parent.horizontalCenter
                y: 12
                text: "掌机 · ZHANGJI 2000"
                color: theme.accentLavender
                font.family: theme.fontCjk
                font.pixelSize: 11
                font.bold: true
                font.letterSpacing: 2
            }

            Column {
                x: 70
                y: 58
                spacing: 3

                Rectangle {
                    anchors.horizontalCenter: parent.horizontalCenter
                    width: 10
                    height: 10
                    radius: 5
                    color: theme.signalPositive
                    border.width: 1
                    border.color: theme.glassHighlight

                    SequentialAnimation on opacity {
                        loops: Animation.Infinite
                        NumberAnimation { to: 0.45; duration: 1400 }
                        NumberAnimation { to: 1.0; duration: 1400 }
                    }
                }

                Text {
                    text: "电源"
                    color: theme.mutedText
                    font.family: theme.fontCjk
                    font.pixelSize: 9
                }
            }

            Item {
                id: directionPad
                x: 60
                y: 140
                width: 124
                height: 124

                Rectangle {
                    anchors.centerIn: parent
                    width: parent.width
                    height: parent.height
                    radius: width / 2
                    color: theme.glassSurface
                    border.width: 1
                    border.color: theme.glassHighlight
                }

                Repeater {
                    model: [
                        { x: 42, y: 8, width: 40, height: 46 },
                        { x: 42, y: 70, width: 40, height: 46 },
                        { x: 8, y: 42, width: 46, height: 40 },
                        { x: 70, y: 42, width: 46, height: 40 }
                    ]

                    Rectangle {
                        x: modelData.x
                        y: modelData.y
                        width: modelData.width
                        height: modelData.height
                        radius: 8
                        border.width: 1
                        border.color: theme.glassHighlight
                        gradient: Gradient {
                            GradientStop { position: 0.0; color: Qt.lighter(theme.accentBlue, 1.3) }
                            GradientStop { position: 1.0; color: theme.accentBlue }
                        }

                        MouseArea {
                            anchors.fill: parent
                            cursorShape: Qt.PointingHandCursor
                            onClicked: {
                                if (index === 2) {
                                    root.wordIndex -= 1;
                                } else if (index === 3) {
                                    root.wordIndex += 1;
                                }
                            }
                        }
                    }
                }

                Rectangle {
                    anchors.centerIn: parent
                    width: 40
                    height: 40
                    color: theme.accentBlue
                    radius: 6
                }
            }

            Rectangle {
                id: screenFrame
                x: 214
                y: 36
                width: 492
                height: 300
                radius: 24
                color: theme.glassHighlight
                border.width: 1
                border.color: theme.glassHighlight

                Rectangle {
                    id: screen
                    anchors.fill: parent
                    anchors.margins: 8
                    radius: 18
                    color: theme.screen
                    clip: true

                    Item {
                        x: 14
                        y: 14
                        width: 96
                        height: 124

                        Rectangle {
                            id: badge
                            width: 86
                            height: 86
                            anchors.horizontalCenter: parent.horizontalCenter
                            radius: width / 2
                            border.width: 3
                            border.color: theme.glassHighlight
                            gradient: Gradient {
                                GradientStop { position: 0.0; color: theme.accentCyan }
                                GradientStop { position: 1.0; color: theme.accentBlue }
                            }

                            Rectangle {
                                anchors.horizontalCenter: parent.horizontalCenter
                                y: 4
                                width: parent.width * 0.7
                                height: parent.height * 0.4
                                radius: height / 2
                                gradient: Gradient {
                                    GradientStop { position: 0.0; color: theme.glassHighlight }
                                    GradientStop { position: 1.0; color: "transparent" }
                                }
                            }

                            Text {
                                anchors.centerIn: parent
                                text: "安"
                                color: theme.onAccent
                                font.family: theme.fontCjk
                                font.pixelSize: 40
                                font.bold: true
                            }
                        }

                        Text {
                            anchors.top: badge.bottom
                            anchors.topMargin: 6
                            anchors.horizontalCenter: parent.horizontalCenter
                            text: "ān · peace"
                            color: theme.mutedText
                            font.family: theme.fontUi
                            font.pixelSize: 10
                        }
                    }

                    InfoCard {
                        x: 120
                        y: 12
                        width: 196
                        height: 132
                        cyber: theme
                        title: "系统"
                        subtitle: "SYSTEM"

                        Column {
                            spacing: 2

                            Repeater {
                                model: ["os", "uptime", "memory", "disk"]

                                Row {
                                    spacing: 8

                                    Text {
                                        width: 52
                                        text: modelData
                                        color: theme.mutedText
                                        font.family: theme.fontMono
                                        font.pixelSize: 11
                                    }

                                    Text {
                                        width: 124
                                        text: root.statValue(modelData, "…")
                                        elide: Text.ElideRight
                                        color: theme.text
                                        font.family: theme.fontMono
                                        font.pixelSize: 11
                                    }
                                }
                            }

                            Row {
                                spacing: 8

                                Text {
                                    width: 52
                                    text: "battery"
                                    color: theme.mutedText
                                    font.family: theme.fontMono
                                    font.pixelSize: 11
                                }

                                Rectangle {
                                    anchors.verticalCenter: parent.verticalCenter
                                    width: 34
                                    height: 12
                                    radius: 3
                                    color: "transparent"
                                    border.width: 1
                                    border.color: theme.text

                                    Rectangle {
                                        x: 2
                                        y: 2
                                        height: parent.height - 4
                                        radius: 1
                                        width: (parent.width - 4) * Math.max(0, Math.min(100, root.statValue("battery_percent", 0))) / 100
                                        color: root.statValue("battery_percent", 100) < 20 ? theme.signalNegative : theme.signalPositive
                                    }
                                }

                                Text {
                                    text: root.stats.battery_percent !== undefined && root.stats.battery_percent !== null ? root.stats.battery_percent + "%" : "AC"
                                    color: theme.text
                                    font.family: theme.fontMono
                                    font.pixelSize: 11
                                }
                            }
                        }
                    }

                    InfoCard {
                        x: 324
                        y: 12
                        width: 146
                        height: 132
                        cyber: theme
                        title: "现在"
                        subtitle: "NOW"

                        Column {
                            width: parent.width
                            spacing: 3

                            Text {
                                width: parent.width
                                text: root.hasPlayer ? "▶ " + root.player.track : "♪ silence"
                                elide: Text.ElideRight
                                color: theme.accentBlue
                                font.family: theme.fontUi
                                font.pixelSize: 12
                                font.bold: true
                            }

                            Text {
                                width: parent.width
                                text: root.hasPlayer ? root.player.artist : "no player"
                                elide: Text.ElideRight
                                color: theme.mutedText
                                font.family: theme.fontUi
                                font.pixelSize: 10
                            }

                            Item { width: 1; height: 6 }

                            Text {
                                text: "time  " + root.period.hanzi + " " + Qt.formatTime(root.now, "h:mm AP")
                                color: theme.text
                                font.family: theme.fontCjk
                                font.pixelSize: 11
                            }

                            Text {
                                text: "day   " + ChineseDate.weekdayHanzi(root.now) + " " + ChineseDate.weekdayEnglishOf(root.now)
                                color: theme.text
                                font.family: theme.fontCjk
                                font.pixelSize: 11
                            }
                        }
                    }

                    InfoCard {
                        x: 120
                        y: 152
                        width: 350
                        height: 60
                        cyber: theme
                        title: "中文角"
                        subtitle: "WORD"

                        Row {
                            spacing: 14
                            anchors.verticalCenter: parent.verticalCenter

                            Text {
                                anchors.verticalCenter: parent.verticalCenter
                                text: root.word.hanzi
                                color: theme.text
                                font.family: theme.fontCjk
                                font.pixelSize: 26
                                font.bold: true
                            }

                            Text {
                                anchors.verticalCenter: parent.verticalCenter
                                text: root.word.pinyin + "  ·  " + root.word.english
                                color: theme.accentBlue
                                font.family: theme.fontUi
                                font.pixelSize: 13
                                font.bold: true
                            }
                        }
                    }

                    Row {
                        x: 14
                        y: 222
                        height: 26
                        spacing: 2

                        Repeater {
                            model: 76

                            Rectangle {
                                readonly property real heightFactor: 0.3 + 0.7 * Math.abs(Math.sin(index * 1.7) * Math.cos(index * 0.37))
                                anchors.bottom: parent.bottom
                                width: 4
                                height: 26 * heightFactor
                                color: index % 9 === 0 ? theme.accentLavender : theme.accentCyan
                                opacity: 0.55

                                Rectangle {
                                    visible: parent.height > 12 && index % 3 === 0
                                    x: 1
                                    y: 3
                                    width: 2
                                    height: 2
                                    color: theme.sun
                                }
                            }
                        }
                    }

                    Row {
                        x: 14
                        y: 258
                        spacing: 2

                        Text {
                            text: "按 开始 键 · press START or ⏎ for a shell"
                            color: theme.mutedText
                            font.family: theme.fontCjk
                            font.pixelSize: 11
                        }

                        Rectangle {
                            width: 7
                            height: 13
                            color: theme.accentCyan
                            opacity: root.now.getSeconds() % 2 === 0 ? 1.0 : 0.0
                        }
                    }
                }
            }

            Row {
                anchors.horizontalCenter: screenFrame.horizontalCenter
                y: 350
                spacing: 40

                GlossyButton {
                    width: 70
                    height: 18
                    isRound: false
                    cyber: theme
                    caption: "选择 SELECT"
                    onClicked: root.toggleMode()
                }

                GlossyButton {
                    width: 70
                    height: 18
                    isRound: false
                    cyber: theme
                    caption: "开始 START"
                    onClicked: root.launchShell()
                }
            }

            GlossyButton {
                x: 790
                y: 140
                width: 64
                height: 64
                cyber: theme
                label: "甲"
                caption: "jiǎ"
                onClicked: root.wordIndex += 1
            }

            GlossyButton {
                x: 730
                y: 210
                width: 56
                height: 56
                cyber: theme
                label: "乙"
                caption: "yǐ"
                onClicked: root.wordIndex -= 1
            }

            Grid {
                x: 760
                y: 300
                columns: 4
                spacing: 6

                Repeater {
                    model: 12
                    Rectangle {
                        width: 5
                        height: 5
                        radius: 2.5
                        color: theme.shadow
                    }
                }
            }
        }
    }
}
