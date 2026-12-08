import QtQuick
import QtQuick.Layouts
import org.kde.plasma.plasmoid
import org.kde.plasma.core as PlasmaCore
import org.kde.plasma.plasma5support as P5Support

PlasmoidItem {
    id: root

    readonly property real designWidth: 240
    readonly property real designHeight: 340
    readonly property string weatherSource: Plasmoid.configuration.source
    readonly property var weatherData: weatherSource.length > 0 ? weatherEngine.data[weatherSource] : undefined
    readonly property bool hasWeather: weatherData !== undefined && weatherData !== null && weatherData["Temperature"] !== undefined
    readonly property real fahrenheitUnitCode: 6002
    readonly property real temperature: hasWeather ? Number(weatherData["Temperature"]) : NaN
    readonly property real temperatureCelsius: hasWeather && Number(weatherData["Temperature Unit"]) === fahrenheitUnitCode ? (temperature - 32) * 5 / 9 : temperature
    readonly property string conditionIcon: hasWeather ? String(weatherData["Condition Icon"] || "") : "weather-clear"
    readonly property var condition: describeCondition(conditionIcon)
    readonly property var comfort: describeComfort(temperatureCelsius)
    property var sunsetMs: null
    readonly property string statsCommand: theme.helperCommand + " stats"

    preferredRepresentation: fullRepresentation
    Plasmoid.backgroundHints: PlasmaCore.Types.NoBackground

    function describeCondition(icon) {
        if (icon.indexOf("storm") >= 0) return { hanzi: "雷雨", pinyin: "léiyǔ", english: "storm", kind: "rain" };
        if (icon.indexOf("snow") >= 0) return { hanzi: "雪", pinyin: "xuě", english: "snow", kind: "snow" };
        if (icon.indexOf("shower") >= 0 || icon.indexOf("rain") >= 0) return { hanzi: "雨", pinyin: "yǔ", english: "rain", kind: "rain" };
        if (icon.indexOf("fog") >= 0 || icon.indexOf("mist") >= 0) return { hanzi: "雾", pinyin: "wù", english: "fog", kind: "cloud" };
        if (icon.indexOf("few") >= 0 || icon.indexOf("partly") >= 0) return { hanzi: "少云", pinyin: "shǎoyún", english: "partly cloudy", kind: "partly" };
        if (icon.indexOf("cloud") >= 0 || icon.indexOf("overcast") >= 0) return { hanzi: "阴", pinyin: "yīn", english: "cloudy", kind: "cloud" };
        if (icon.indexOf("night") >= 0) return { hanzi: "晴", pinyin: "qíng", english: "clear", kind: "moon" };
        return { hanzi: "晴", pinyin: "qíng", english: "clear", kind: "sun" };
    }

    function describeComfort(celsius) {
        if (isNaN(celsius)) return { hanzi: "—", pinyin: "", english: "no data" };
        if (celsius < 5) return { hanzi: "寒冷", pinyin: "hánlěng", english: "cold" };
        if (celsius < 15) return { hanzi: "凉", pinyin: "liáng", english: "cool" };
        if (celsius < 24) return { hanzi: "凉快", pinyin: "liángkuai", english: "neutral" };
        if (celsius < 30) return { hanzi: "暖和", pinyin: "nuǎnhuo", english: "warm" };
        return { hanzi: "炎热", pinyin: "yánrè", english: "hot" };
    }

    CyberTheme { id: theme }

    P5Support.DataSource {
        id: weatherEngine
        engine: "weather"
        connectedSources: root.weatherSource.length > 0 ? [root.weatherSource] : []
        interval: 30 * 60 * 1000
    }

    P5Support.DataSource {
        id: helper
        engine: "executable"
        connectedSources: []
        onNewData: (source, data) => {
            disconnectSource(source);
            try {
                root.sunsetMs = JSON.parse(data["stdout"]).sunset_ms;
            } catch (error) {
                root.sunsetMs = null;
            }
        }
    }

    Timer {
        interval: 10 * 60 * 1000
        running: true
        repeat: true
        triggeredOnStart: true
        onTriggered: helper.connectSource(root.statsCommand)
    }

    fullRepresentation: Item {
        Layout.preferredWidth: root.designWidth
        Layout.preferredHeight: root.designHeight
        Layout.minimumWidth: root.designWidth / 2
        Layout.minimumHeight: root.designHeight / 2

        Item {
            width: root.designWidth
            height: root.designHeight
            anchors.centerIn: parent
            scale: Math.min(parent.width / width, parent.height / height)

            Item {
                id: porthole
                x: 20
                y: 6
                width: 200
                height: 200

                Rectangle {
                    anchors.fill: parent
                    anchors.topMargin: 6
                    anchors.bottomMargin: -6
                    radius: width / 2
                    color: theme.shadow
                }

                Rectangle {
                    anchors.fill: parent
                    radius: width / 2
                    border.width: 2
                    border.color: theme.glassHighlight
                    gradient: Gradient {
                        GradientStop { position: 0.0; color: Qt.lighter(theme.accentCyan, 1.3) }
                        GradientStop { position: 0.5; color: theme.accentBlue }
                        GradientStop { position: 1.0; color: Qt.darker(theme.accentBlue, 1.6) }
                    }
                }

                Repeater {
                    model: 10
                    Rectangle {
                        readonly property real angle: index * 2 * Math.PI / 10
                        width: 10
                        height: 10
                        radius: 5
                        x: porthole.width / 2 + Math.cos(angle) * 87 - width / 2
                        y: porthole.height / 2 + Math.sin(angle) * 87 - height / 2
                        border.width: 1
                        border.color: theme.shadow
                        gradient: Gradient {
                            GradientStop { position: 0.0; color: theme.onAccent }
                            GradientStop { position: 1.0; color: theme.mutedText }
                        }
                    }
                }

                Rectangle {
                    id: sky
                    anchors.centerIn: parent
                    width: 150
                    height: 150
                    radius: width / 2
                    clip: true
                    border.width: 3
                    border.color: Qt.darker(theme.accentBlue, 1.4)
                    gradient: Gradient {
                        GradientStop { position: 0.0; color: theme.isDarkMode ? theme.accentBlue : theme.accentCyan }
                        GradientStop { position: 1.0; color: theme.isDarkMode ? theme.background : theme.accentBlue }
                    }

                    Item {
                        id: sun
                        visible: root.condition.kind === "sun" || root.condition.kind === "partly"
                        width: 56
                        height: 56
                        x: root.condition.kind === "partly" ? 30 : (sky.width - width) / 2
                        y: root.condition.kind === "partly" ? 26 : (sky.height - height) / 2

                        RotationAnimation on rotation {
                            from: 0
                            to: 360
                            duration: 60000
                            loops: Animation.Infinite
                        }

                        Repeater {
                            model: 12
                            Rectangle {
                                x: sun.width / 2 - width / 2
                                y: -8
                                width: 4
                                height: 12
                                radius: 2
                                color: theme.sun
                                transform: Rotation {
                                    origin.x: 2
                                    origin.y: sun.height / 2 + 8
                                    angle: index * 30
                                }
                            }
                        }

                        Rectangle {
                            anchors.fill: parent
                            radius: width / 2
                            gradient: Gradient {
                                GradientStop { position: 0.0; color: Qt.lighter(theme.sun, 1.25) }
                                GradientStop { position: 1.0; color: theme.sun }
                            }
                        }
                    }

                    Item {
                        visible: root.condition.kind === "moon"
                        anchors.centerIn: parent
                        width: 54
                        height: 54

                        Rectangle {
                            anchors.fill: parent
                            radius: width / 2
                            color: theme.sun
                        }

                        Rectangle {
                            x: 16
                            y: -6
                            width: 52
                            height: 52
                            radius: width / 2
                            color: theme.isDarkMode ? theme.accentBlue : theme.accentCyan
                        }
                    }

                    Item {
                        id: cloud
                        visible: root.condition.kind !== "sun" && root.condition.kind !== "moon"
                        width: 96
                        height: 50
                        x: (sky.width - width) / 2 + (root.condition.kind === "partly" ? 14 : 0)
                        y: root.condition.kind === "partly" ? 66 : 46

                        Repeater {
                            model: [
                                { x: 0, y: 20, size: 34 },
                                { x: 20, y: 4, size: 46 },
                                { x: 50, y: 12, size: 40 },
                                { x: 14, y: 22, size: 70 }
                            ]
                            Rectangle {
                                x: modelData.x
                                y: modelData.y
                                width: modelData.size
                                height: modelData.size === 70 ? 30 : modelData.size
                                radius: height / 2
                                color: theme.onAccent
                                opacity: 0.95
                            }
                        }
                    }

                    Repeater {
                        model: root.condition.kind === "rain" || root.condition.kind === "snow" ? 6 : 0
                        Rectangle {
                            x: cloud.x + 14 + index * 13
                            y: cloud.y + cloud.height + 4 + (index % 2) * 8
                            width: root.condition.kind === "snow" ? 6 : 3
                            height: root.condition.kind === "snow" ? 6 : 12
                            radius: width / 2
                            color: root.condition.kind === "snow" ? theme.onAccent : theme.accentCyan
                        }
                    }

                    Rectangle {
                        x: 16
                        y: 10
                        width: 92
                        height: 44
                        radius: 22
                        rotation: -24
                        gradient: Gradient {
                            GradientStop { position: 0.0; color: theme.glassHighlight }
                            GradientStop { position: 1.0; color: "transparent" }
                        }
                    }
                }
            }

            Item {
                x: 10
                y: 218
                width: 220
                height: 112

                GlassPanel {
                    anchors.fill: parent
                    cyber: theme
                    radius: 18
                }

                Item {
                    id: thermometer
                    x: 14
                    y: 16
                    width: 18
                    height: 80

                    Rectangle {
                        x: 4
                        width: 10
                        height: 66
                        radius: 5
                        color: theme.glassHighlight
                        border.width: 1
                        border.color: theme.glassHighlight

                        Rectangle {
                            anchors.bottom: parent.bottom
                            anchors.horizontalCenter: parent.horizontalCenter
                            width: 6
                            radius: 3
                            height: isNaN(root.temperatureCelsius) ? 8 : Math.max(8, Math.min(62, (root.temperatureCelsius + 10) / 50 * 62))
                            color: theme.signalNegative
                        }
                    }

                    Rectangle {
                        y: 60
                        width: 18
                        height: 18
                        radius: 9
                        color: theme.signalNegative
                        border.width: 1
                        border.color: theme.glassHighlight
                    }
                }

                Column {
                    x: 44
                    y: 10
                    spacing: 2

                    Row {
                        spacing: 8

                        Text {
                            text: root.hasWeather ? Math.round(root.temperature) + "°" : "—°"
                            color: theme.text
                            font.family: theme.fontUi
                            font.pixelSize: 34
                            font.bold: true
                        }

                        Column {
                            anchors.verticalCenter: parent.verticalCenter

                            Text {
                                text: root.comfort.hanzi
                                color: theme.accentBlue
                                font.family: theme.fontCjk
                                font.pixelSize: 15
                                font.bold: true
                            }

                            Text {
                                text: root.comfort.pinyin + (root.comfort.pinyin.length > 0 ? " · " : "") + root.comfort.english
                                color: theme.mutedText
                                font.family: theme.fontUi
                                font.pixelSize: 9
                            }
                        }
                    }

                    Text {
                        text: root.hasWeather
                            ? root.condition.hanzi + "  " + root.condition.pinyin + " · " + root.condition.english
                            : "PLACEHOLDER · set a weather source"
                        color: root.hasWeather ? theme.text : theme.signalWarning
                        font.family: theme.fontCjk
                        font.pixelSize: 11
                    }

                    Text {
                        text: "日落 rìluò · " + (root.sunsetMs ? Qt.formatTime(new Date(root.sunsetMs), "h:mm AP") : "--:--")
                        color: theme.mutedText
                        font.family: theme.fontCjk
                        font.pixelSize: 11
                    }
                }
            }
        }
    }
}
