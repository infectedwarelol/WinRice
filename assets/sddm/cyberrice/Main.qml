import QtQuick
import QtQuick.Controls

Rectangle {
    id: root

    property int sessionIndex: sessionModel.lastIndex
    property date now: new Date()

    width: 1920
    height: 1080
    color: config.background

    Connections {
        target: sddm
        function onLoginFailed() {
            errorText.text = "登录失败 · login failed";
            passwordField.text = "";
            passwordField.forceActiveFocus();
        }
        function onLoginSucceeded() {
            errorText.text = "";
        }
    }

    Timer {
        interval: 1000
        running: true
        repeat: true
        onTriggered: root.now = new Date()
    }

    Image {
        anchors.fill: parent
        source: config.background_image
        fillMode: Image.PreserveAspectCrop
        sourceSize.width: width
        sourceSize.height: height
        asynchronous: true
    }

    Column {
        anchors.horizontalCenter: parent.horizontalCenter
        y: parent.height * 0.12
        spacing: 4

        Text {
            anchors.horizontalCenter: parent.horizontalCenter
            text: Qt.formatTime(root.now, "hh:mm")
            color: config.on_accent
            font.family: config.font_mono
            font.pixelSize: 96
            font.bold: true
        }

        Text {
            anchors.horizontalCenter: parent.horizontalCenter
            text: Qt.formatDate(root.now, "dddd, MMMM d")
            color: config.on_accent
            font.family: config.font_ui
            font.pixelSize: 20
        }
    }

    Rectangle {
        id: card
        anchors.centerIn: parent
        width: 440
        height: 330
        radius: 28
        color: config.glass
        border.width: 1
        border.color: config.highlight

        Rectangle {
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.top: parent.top
            anchors.margins: 2
            height: parent.height * 0.45
            radius: 26
            gradient: Gradient {
                GradientStop { position: 0.0; color: config.highlight }
                GradientStop { position: 1.0; color: "transparent" }
            }
        }

        Column {
            anchors.centerIn: parent
            width: parent.width - 64
            spacing: 14

            Text {
                anchors.horizontalCenter: parent.horizontalCenter
                text: "两千 · CYBERRICE"
                color: config.label
                font.family: config.font_cjk
                font.pixelSize: 14
                font.bold: true
                font.letterSpacing: 3
            }

            TextField {
                id: userField
                width: parent.width
                height: 40
                text: userModel.lastUser
                placeholderText: "用户 · user"
                color: config.text
                font.family: config.font_ui
                font.pixelSize: 14
                background: Rectangle {
                    radius: height / 2
                    color: config.highlight
                    border.width: 1
                    border.color: userField.activeFocus ? config.accent_soft : config.highlight
                }
                KeyNavigation.tab: passwordField
            }

            TextField {
                id: passwordField
                width: parent.width
                height: 40
                echoMode: TextInput.Password
                placeholderText: "密码 · password"
                color: config.text
                font.family: config.font_ui
                font.pixelSize: 14
                focus: true
                background: Rectangle {
                    radius: height / 2
                    color: config.highlight
                    border.width: 1
                    border.color: passwordField.activeFocus ? config.accent_soft : config.highlight
                }
                Keys.onReturnPressed: sddm.login(userField.text, passwordField.text, root.sessionIndex)
                Keys.onEnterPressed: sddm.login(userField.text, passwordField.text, root.sessionIndex)
                KeyNavigation.tab: loginButton
            }

            ComboBox {
                id: sessionBox
                width: parent.width
                height: 34
                model: sessionModel
                textRole: "name"
                currentIndex: root.sessionIndex
                font.family: config.font_ui
                onActivated: index => root.sessionIndex = index
            }

            Button {
                id: loginButton
                width: parent.width
                height: 42
                text: "登录 · log in"
                font.family: config.font_cjk
                font.bold: true
                contentItem: Text {
                    text: loginButton.text
                    font: loginButton.font
                    color: config.on_accent
                    horizontalAlignment: Text.AlignHCenter
                    verticalAlignment: Text.AlignVCenter
                }
                background: Rectangle {
                    radius: height / 2
                    gradient: Gradient {
                        GradientStop { position: 0.0; color: config.accent_soft }
                        GradientStop { position: 1.0; color: config.accent }
                    }
                }
                onClicked: sddm.login(userField.text, passwordField.text, root.sessionIndex)
            }

            Text {
                id: errorText
                anchors.horizontalCenter: parent.horizontalCenter
                color: config.negative
                font.family: config.font_cjk
                font.pixelSize: 12
            }
        }
    }

    Row {
        anchors.right: parent.right
        anchors.bottom: parent.bottom
        anchors.margins: 24
        spacing: 10

        Repeater {
            model: [
                { label: "睡眠 · sleep", isAvailable: sddm.canSuspend, action: "suspend" },
                { label: "重启 · restart", isAvailable: sddm.canReboot, action: "reboot" },
                { label: "关机 · shut down", isAvailable: sddm.canPowerOff, action: "poweroff" }
            ]

            Rectangle {
                visible: modelData.isAvailable
                width: powerLabel.implicitWidth + 28
                height: 34
                radius: 17
                color: config.glass
                border.width: 1
                border.color: config.highlight

                Text {
                    id: powerLabel
                    anchors.centerIn: parent
                    text: modelData.label
                    color: config.text
                    font.family: config.font_cjk
                    font.pixelSize: 12
                }

                MouseArea {
                    anchors.fill: parent
                    cursorShape: Qt.PointingHandCursor
                    onClicked: {
                        if (modelData.action === "suspend") {
                            sddm.suspend();
                        } else if (modelData.action === "reboot") {
                            sddm.reboot();
                        } else {
                            sddm.powerOff();
                        }
                    }
                }
            }
        }
    }
}
