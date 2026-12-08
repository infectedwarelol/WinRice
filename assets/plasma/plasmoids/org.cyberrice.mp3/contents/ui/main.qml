import QtQuick
import QtQuick.Layouts
import org.kde.plasma.plasmoid
import org.kde.plasma.core as PlasmaCore
import org.kde.kirigami as Kirigami
import org.kde.plasma.private.mpris as Mpris

PlasmoidItem {
    id: root

    readonly property real designWidth: 210
    readonly property real designHeight: 390
    readonly property var player: mpris.currentPlayer
    readonly property bool hasPlayer: player !== null && player !== undefined
    readonly property bool isPlaying: hasPlayer && player.playbackStatus === Mpris.PlaybackStatus.Playing
    readonly property string track: hasPlayer && player.track ? player.track : "no player"
    readonly property string artist: hasPlayer && player.artist ? player.artist : "start any MPRIS player"
    readonly property string artUrl: hasPlayer && player.artUrl ? String(player.artUrl) : ""
    readonly property real lengthMicroseconds: hasPlayer ? player.length : 0
    property real positionMicroseconds: hasPlayer ? player.position : 0
    readonly property bool isShuffleOn: hasPlayer && player.shuffle === Mpris.ShuffleStatus.On

    preferredRepresentation: fullRepresentation
    Plasmoid.backgroundHints: PlasmaCore.Types.NoBackground

    function formatTime(microseconds) {
        const totalSeconds = Math.max(0, Math.floor(microseconds / 1000000));
        const seconds = totalSeconds % 60;
        return Math.floor(totalSeconds / 60) + ":" + (seconds < 10 ? "0" : "") + seconds;
    }

    function togglePlayback() {
        if (hasPlayer) {
            player.PlayPause();
        }
    }

    CyberTheme { id: theme }

    Mpris.Mpris2Model { id: mpris }

    Timer {
        interval: 1000
        running: root.isPlaying
        repeat: true
        onTriggered: {
            if (root.hasPlayer) {
                root.player.updatePosition();
                root.positionMicroseconds = root.player.position;
            }
        }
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

            GlassPanel {
                anchors.fill: parent
                cyber: theme
                radius: 36
            }

            Text {
                anchors.horizontalCenter: parent.horizontalCenter
                y: 10
                text: "音乐 · MP3"
                color: theme.accentLavender
                font.family: theme.fontCjk
                font.pixelSize: 10
                font.bold: true
                font.letterSpacing: 1.5
            }

            Rectangle {
                id: screen
                x: 18
                y: 30
                width: parent.width - 36
                height: 178
                radius: 16
                color: theme.screen
                border.width: 1
                border.color: theme.glassHighlight
                clip: true

                Text {
                    x: 10
                    y: 8
                    text: "随机"
                    color: root.isShuffleOn ? theme.accentBlue : theme.mutedText
                    font.family: theme.fontCjk
                    font.pixelSize: 10
                    font.bold: true

                    MouseArea {
                        anchors.fill: parent
                        anchors.margins: -6
                        cursorShape: Qt.PointingHandCursor
                        onClicked: {
                            if (root.hasPlayer) {
                                root.player.shuffle = root.isShuffleOn ? Mpris.ShuffleStatus.Off : Mpris.ShuffleStatus.On;
                            }
                        }
                    }
                }

                Item {
                    id: disc
                    anchors.horizontalCenter: parent.horizontalCenter
                    y: 18
                    width: 88
                    height: 88

                    RotationAnimation on rotation {
                        running: root.isPlaying
                        from: disc.rotation
                        to: disc.rotation + 360
                        duration: 8000
                        loops: Animation.Infinite
                    }

                    Rectangle {
                        anchors.fill: parent
                        radius: width / 2
                        border.width: 2
                        border.color: theme.glassHighlight
                        gradient: Gradient {
                            GradientStop { position: 0.0; color: theme.accentLavender }
                            GradientStop { position: 0.5; color: theme.accentCyan }
                            GradientStop { position: 1.0; color: theme.accentBlue }
                        }
                    }

                    Kirigami.ShadowedImage {
                        anchors.fill: parent
                        anchors.margins: 3
                        visible: root.artUrl.length > 0
                        source: root.artUrl
                        radius: width / 2
                        fillMode: Image.PreserveAspectCrop
                    }

                    Rectangle {
                        anchors.centerIn: parent
                        width: 18
                        height: 18
                        radius: 9
                        color: theme.screen
                        border.width: 2
                        border.color: theme.glassHighlight
                    }
                }

                Column {
                    anchors.horizontalCenter: parent.horizontalCenter
                    y: 112
                    width: parent.width - 20
                    spacing: 1

                    Text {
                        width: parent.width
                        horizontalAlignment: Text.AlignHCenter
                        text: root.track
                        elide: Text.ElideRight
                        color: theme.text
                        font.family: theme.fontUi
                        font.pixelSize: 13
                        font.bold: true
                    }

                    Text {
                        width: parent.width
                        horizontalAlignment: Text.AlignHCenter
                        text: root.artist
                        elide: Text.ElideRight
                        color: theme.mutedText
                        font.family: theme.fontUi
                        font.pixelSize: 10
                    }

                    Item {
                        width: parent.width
                        height: 18

                        Rectangle {
                            anchors.verticalCenter: parent.verticalCenter
                            width: parent.width
                            height: 5
                            radius: 2.5
                            color: theme.glassSurface
                            border.width: 1
                            border.color: theme.glassHighlight

                            Rectangle {
                                height: parent.height
                                radius: 2.5
                                width: root.lengthMicroseconds > 0 ? parent.width * Math.min(1, root.positionMicroseconds / root.lengthMicroseconds) : 0
                                gradient: Gradient {
                                    orientation: Gradient.Horizontal
                                    GradientStop { position: 0.0; color: theme.accentCyan }
                                    GradientStop { position: 1.0; color: theme.accentBlue }
                                }
                            }
                        }
                    }

                    Item {
                        width: parent.width
                        height: 10

                        Text {
                            text: root.formatTime(root.positionMicroseconds)
                            color: theme.mutedText
                            font.family: theme.fontMono
                            font.pixelSize: 8
                        }

                        Text {
                            anchors.right: parent.right
                            text: root.formatTime(root.lengthMicroseconds)
                            color: theme.mutedText
                            font.family: theme.fontMono
                            font.pixelSize: 8
                        }
                    }
                }
            }

            Item {
                id: wheel
                anchors.horizontalCenter: parent.horizontalCenter
                y: 226
                width: 144
                height: 144

                Rectangle {
                    anchors.fill: parent
                    anchors.topMargin: 4
                    anchors.bottomMargin: -4
                    radius: width / 2
                    color: theme.shadow
                }

                Rectangle {
                    anchors.fill: parent
                    radius: width / 2
                    border.width: 1
                    border.color: theme.glassHighlight
                    gradient: Gradient {
                        GradientStop { position: 0.0; color: theme.glassHighlight }
                        GradientStop { position: 1.0; color: theme.glassSurface }
                    }
                }

                Repeater {
                    model: [
                        { label: "MENU", x: 0.5, y: 0.13, action: "menu" },
                        { label: "⏮", x: 0.13, y: 0.5, action: "previous" },
                        { label: "⏭", x: 0.87, y: 0.5, action: "next" },
                        { label: "⏯", x: 0.5, y: 0.87, action: "toggle" }
                    ]

                    Text {
                        x: wheel.width * modelData.x - width / 2
                        y: wheel.height * modelData.y - height / 2
                        text: modelData.label
                        color: theme.text
                        font.family: theme.fontUi
                        font.pixelSize: modelData.label === "MENU" ? 10 : 15
                        font.bold: true

                        MouseArea {
                            anchors.fill: parent
                            anchors.margins: -10
                            cursorShape: Qt.PointingHandCursor
                            onClicked: {
                                if (!root.hasPlayer) {
                                    return;
                                }
                                if (modelData.action === "menu") {
                                    root.player.Raise();
                                } else if (modelData.action === "previous") {
                                    root.player.Previous();
                                } else if (modelData.action === "next") {
                                    root.player.Next();
                                } else {
                                    root.togglePlayback();
                                }
                            }
                        }
                    }
                }

                GlossyButton {
                    anchors.centerIn: parent
                    width: 56
                    height: 56
                    cyber: theme
                    label: root.isPlaying ? "❚❚" : "▶"
                    fontFamily: theme.fontUi
                    isActive: root.isPlaying
                    onClicked: root.togglePlayback()
                }
            }
        }
    }
}
