import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.plasma.plasmoid
import org.kde.plasma.core as PlasmaCore
import org.kde.kirigami as Kirigami
import "ChineseDate.js" as ChineseDate

PlasmoidItem {
    id: root

    readonly property real designWidth: 250
    readonly property real designHeight: 360
    readonly property real lineSpacing: 22

    preferredRepresentation: fullRepresentation
    Plasmoid.backgroundHints: PlasmaCore.Types.NoBackground

    function timestamp() {
        const now = new Date();
        return ChineseDate.dateHanzi(now) + " " + ChineseDate.twoDigits(now.getHours()) + ":" + ChineseDate.twoDigits(now.getMinutes()) + " —";
    }

    CyberTheme { id: theme }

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
                anchors.topMargin: 12
                cyber: theme
                radius: 30
            }

            Rectangle {
                anchors.horizontalCenter: parent.horizontalCenter
                y: 0
                width: 110
                height: 26
                radius: 13
                border.width: 1
                border.color: theme.glassHighlight
                gradient: Gradient {
                    GradientStop { position: 0.0; color: theme.glassHighlight }
                    GradientStop { position: 1.0; color: theme.glassSurface }
                }

                Text {
                    anchors.centerIn: parent
                    text: "笔记 · PDA"
                    color: theme.text
                    font.family: theme.fontCjk
                    font.pixelSize: 12
                    font.bold: true
                }
            }

            Rectangle {
                id: paper
                x: 20
                y: 38
                width: parent.width - 40
                height: 252
                radius: 10
                color: theme.paper
                border.width: 1
                border.color: theme.glassHighlight
                clip: true

                Repeater {
                    model: Math.floor(paper.height / root.lineSpacing)
                    Rectangle {
                        x: 0
                        y: 30 + index * root.lineSpacing
                        width: paper.width
                        height: 1
                        color: theme.paperLine
                    }
                }

                Rectangle {
                    x: 22
                    width: 1
                    height: paper.height
                    color: theme.signalNegative
                    opacity: 0.45
                }

                QQC2.ScrollView {
                    anchors.fill: parent
                    anchors.leftMargin: 28
                    anchors.rightMargin: 8
                    anchors.topMargin: 12

                    QQC2.TextArea {
                        id: editor
                        wrapMode: TextEdit.Wrap
                        color: theme.paperInk
                        selectionColor: theme.accentCyan
                        selectedTextColor: theme.onAccent
                        font.family: theme.fontMono
                        font.pixelSize: 13
                        topPadding: 0
                        leftPadding: 0
                        background: null
                        onTextChanged: saveTimer.restart()

                        Component.onCompleted: {
                            if (!Plasmoid.configuration.hasStarted) {
                                Plasmoid.configuration.hasStarted = true;
                                text = "hello world " + root.timestamp() + "\n";
                                return;
                            }
                            text = Plasmoid.configuration.noteText;
                        }
                    }
                }
            }

            Timer {
                id: saveTimer
                interval: 600
                onTriggered: Plasmoid.configuration.noteText = editor.text
            }

            Row {
                anchors.horizontalCenter: parent.horizontalCenter
                y: 304
                spacing: 18

                Repeater {
                    model: [
                        { icon: "application-menu", action: "stamp" },
                        { icon: "call-start", action: "undo" },
                        { icon: "mail-message", action: "copy" },
                        { icon: "view-list-details", action: "bullet" }
                    ]

                    Item {
                        width: 36
                        height: 36

                        GlossyButton {
                            anchors.fill: parent
                            cyber: theme
                            onClicked: {
                                if (modelData.action === "stamp") {
                                    editor.insert(editor.cursorPosition, root.timestamp() + " ");
                                } else if (modelData.action === "undo") {
                                    editor.undo();
                                } else if (modelData.action === "copy") {
                                    editor.selectAll();
                                    editor.copy();
                                    editor.deselect();
                                } else {
                                    editor.insert(editor.cursorPosition, "\n• ");
                                }
                                editor.forceActiveFocus();
                            }
                        }

                        Kirigami.Icon {
                            anchors.centerIn: parent
                            width: 18
                            height: 18
                            source: modelData.icon
                            color: theme.onAccent
                            isMask: true
                        }
                    }
                }
            }
        }
    }
}
