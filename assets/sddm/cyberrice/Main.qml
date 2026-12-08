import QtQuick 2.15

Rectangle {
    id: root
    width: 1920
    height: 1080

    readonly property color skyTop: config.skyTop
    readonly property color skyBottom: config.skyBottom
    readonly property color glass: config.glass
    readonly property color glassEdge: config.glassEdge
    readonly property color accent: config.accent
    readonly property color accentBright: config.accentBright
    readonly property color accentDeep: config.accentDeep
    readonly property color textColor: config.text
    readonly property color textMuted: config.textMuted
    readonly property color textOnAccent: config.textOnAccent
    readonly property color negative: config.negative
    readonly property color surface: config.surface
    readonly property string uiFont: config.fontFamily
    readonly property string monoFont: config.monoFontFamily
    readonly property int basePointSize: Number(config.fontPointSize)
    property int selectedSessionIndex: sessionModel.lastIndex

    gradient: Gradient {
        GradientStop { position: 0.0; color: root.skyTop }
        GradientStop { position: 1.0; color: root.skyBottom }
    }

    Image {
        anchors.fill: parent
        source: config.background
        fillMode: Image.PreserveAspectCrop
        sourceSize.width: root.width
        sourceSize.height: root.height
        asynchronous: true
    }

    Connections {
        target: sddm
        function onLoginFailed() {
            errorLabel.text = "Login failed"
            passwordInput.text = ""
            passwordInput.forceActiveFocus()
        }
        function onLoginSucceeded() {
            errorLabel.text = ""
        }
    }

    Column {
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.top: parent.top
        anchors.topMargin: root.height * 0.12
        spacing: 4

        Text {
            id: clockLabel
            anchors.horizontalCenter: parent.horizontalCenter
            font.family: root.monoFont
            font.pointSize: root.basePointSize * 5
            color: root.textColor
            text: Qt.formatTime(new Date(), "HH:mm")
        }

        Text {
            id: dateLabel
            anchors.horizontalCenter: parent.horizontalCenter
            font.family: root.monoFont
            font.pointSize: root.basePointSize + 2
            font.letterSpacing: 2
            color: root.textColor
            text: Qt.formatDate(new Date(), "yyyy.MM.dd  dddd").toUpperCase()
        }
    }

    Timer {
        interval: 1000
        running: true
        repeat: true
        onTriggered: {
            clockLabel.text = Qt.formatTime(new Date(), "HH:mm")
            dateLabel.text = Qt.formatDate(new Date(), "yyyy.MM.dd  dddd").toUpperCase()
        }
    }

    Rectangle {
        id: card
        width: 420
        height: cardContent.implicitHeight + 56
        anchors.centerIn: parent
        anchors.verticalCenterOffset: root.height * 0.06
        radius: 26
        color: root.surface
        border.color: root.glassEdge
        border.width: 2

        Rectangle {
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.top: parent.top
            anchors.margins: 4
            height: parent.height * 0.42
            radius: parent.radius - 4
            gradient: Gradient {
                GradientStop { position: 0.0; color: root.glassEdge }
                GradientStop { position: 1.0; color: "transparent" }
            }
            opacity: 0.6
        }

        Column {
            id: cardContent
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.top: parent.top
            anchors.margins: 28
            spacing: 14

            Text {
                text: "CYBERRICE // SIGN IN"
                font.family: root.monoFont
                font.pointSize: root.basePointSize - 1
                font.letterSpacing: 3
                color: root.textMuted
            }

            Rectangle {
                width: parent.width
                height: 44
                radius: 22
                color: root.glass
                border.color: userInput.activeFocus ? root.accent : root.accentBright
                border.width: 2

                TextInput {
                    id: userInput
                    anchors.fill: parent
                    anchors.leftMargin: 18
                    anchors.rightMargin: 18
                    verticalAlignment: TextInput.AlignVCenter
                    font.family: root.uiFont
                    font.pointSize: root.basePointSize + 1
                    color: root.textColor
                    selectionColor: root.accent
                    selectedTextColor: root.textOnAccent
                    text: userModel.lastUser
                    KeyNavigation.tab: passwordInput
                    onAccepted: passwordInput.forceActiveFocus()
                }
            }

            Rectangle {
                width: parent.width
                height: 44
                radius: 22
                color: root.glass
                border.color: passwordInput.activeFocus ? root.accent : root.accentBright
                border.width: 2

                TextInput {
                    id: passwordInput
                    anchors.fill: parent
                    anchors.leftMargin: 18
                    anchors.rightMargin: 18
                    verticalAlignment: TextInput.AlignVCenter
                    echoMode: TextInput.Password
                    font.family: root.uiFont
                    font.pointSize: root.basePointSize + 1
                    color: root.textColor
                    selectionColor: root.accent
                    selectedTextColor: root.textOnAccent
                    focus: true
                    KeyNavigation.tab: loginButton
                    onAccepted: sddm.login(userInput.text, passwordInput.text, root.selectedSessionIndex)
                }
            }

            Rectangle {
                id: loginButton
                width: parent.width
                height: 44
                radius: 22
                activeFocusOnTab: true
                border.color: activeFocus ? root.accentDeep : root.accentBright
                border.width: 2
                gradient: Gradient {
                    GradientStop { position: 0.0; color: root.accentBright }
                    GradientStop { position: 0.5; color: root.accent }
                    GradientStop { position: 1.0; color: root.accentDeep }
                }

                Text {
                    anchors.centerIn: parent
                    text: "Log in"
                    font.family: root.uiFont
                    font.pointSize: root.basePointSize + 1
                    font.weight: Font.DemiBold
                    color: root.textOnAccent
                }

                MouseArea {
                    anchors.fill: parent
                    cursorShape: Qt.PointingHandCursor
                    onClicked: sddm.login(userInput.text, passwordInput.text, root.selectedSessionIndex)
                }

                Keys.onReturnPressed: sddm.login(userInput.text, passwordInput.text, root.selectedSessionIndex)
                Keys.onEnterPressed: sddm.login(userInput.text, passwordInput.text, root.selectedSessionIndex)
            }

            Text {
                id: errorLabel
                width: parent.width
                horizontalAlignment: Text.AlignHCenter
                font.family: root.uiFont
                font.pointSize: root.basePointSize
                color: root.negative
                text: ""
            }
        }
    }

    Row {
        anchors.bottom: parent.bottom
        anchors.right: parent.right
        anchors.margins: 28
        spacing: 12

        Repeater {
            model: [
                { label: "SESSION", isEnabled: sessionModel.rowCount() > 1, action: "session" },
                { label: "REBOOT", isEnabled: sddm.canReboot, action: "reboot" },
                { label: "POWER OFF", isEnabled: sddm.canPowerOff, action: "poweroff" }
            ]

            delegate: Rectangle {
                visible: modelData.isEnabled
                width: actionLabel.implicitWidth + 32
                height: 36
                radius: 18
                color: root.surface
                border.color: actionArea.containsMouse ? root.accent : root.glassEdge
                border.width: 2

                Text {
                    id: actionLabel
                    anchors.centerIn: parent
                    font.family: root.monoFont
                    font.pointSize: root.basePointSize - 1
                    font.letterSpacing: 2
                    color: root.textColor
                    text: modelData.action === "session"
                        ? modelData.label + " " + (root.selectedSessionIndex + 1)
                        : modelData.label
                }

                MouseArea {
                    id: actionArea
                    anchors.fill: parent
                    hoverEnabled: true
                    cursorShape: Qt.PointingHandCursor
                    onClicked: {
                        if (modelData.action === "session") {
                            root.selectedSessionIndex = (root.selectedSessionIndex + 1) % sessionModel.rowCount()
                            return
                        }
                        if (modelData.action === "reboot") {
                            sddm.reboot()
                            return
                        }
                        sddm.powerOff()
                    }
                }
            }
        }
    }
}
