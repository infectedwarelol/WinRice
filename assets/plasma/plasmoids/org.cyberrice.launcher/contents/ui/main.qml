import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.plasma.plasmoid
import org.kde.plasma.core as PlasmaCore
import org.kde.plasma.plasma5support as P5Support
import org.kde.plasma.private.kicker as Kicker
import org.kde.kirigami as Kirigami
import org.kde.coreaddons as KCoreAddons

PlasmoidItem {
    id: root

    property int categoryIndex: 0
    property string searchText: ""
    readonly property bool isSearching: searchText.length > 0
    readonly property var gridModel: isSearching
        ? (runnerModel.count > 0 ? runnerModel.modelForRow(0) : null)
        : rootModel.modelForRow(categoryIndex)

    preferredRepresentation: compactRepresentation
    Plasmoid.icon: "start-here-kde"
    switchWidth: Kirigami.Units.gridUnit * 30
    switchHeight: Kirigami.Units.gridUnit * 24

    onExpandedChanged: {
        if (!root.expanded) {
            searchText = "";
        }
    }

    function runCommand(command) {
        executable.connectSource(command);
        root.expanded = false;
    }

    function launch(model, row) {
        if (!model) {
            return;
        }
        model.trigger(row, "", null);
        root.expanded = false;
    }

    CyberTheme { id: theme }

    KCoreAddons.KUser { id: currentUser }

    Kicker.RootModel {
        id: rootModel
        autoPopulate: false
        appletInterface: root
        flat: true
        sorted: true
        showSeparators: false
        showTopLevelItems: true
        showAllApps: true
        showAllAppsCategorized: false
        showRecentApps: false
        showRecentDocs: false
        showPowerSession: false
        Component.onCompleted: refresh()
    }

    Kicker.RunnerModel {
        id: runnerModel
        appletInterface: root
        mergeResults: true
        favoritesModel: rootModel.favoritesModel
        query: root.searchText
    }

    P5Support.DataSource {
        id: executable
        engine: "executable"
        connectedSources: []
        onNewData: (source, data) => disconnectSource(source)
    }

    compactRepresentation: Item {
        Layout.minimumWidth: orb.width + 12
        Layout.preferredWidth: orb.width + 12

        Rectangle {
            id: orb
            readonly property bool isLit: root.expanded || pointer.containsMouse
            anchors.centerIn: parent
            width: Math.min(parent.height - 2, 38)
            height: width
            radius: width / 2
            border.width: 1
            border.color: Qt.darker(theme.accentBlue, 1.6)
            gradient: Gradient {
                GradientStop { position: 0.0; color: orb.isLit ? Qt.lighter(theme.accentCyan, 1.3) : theme.accentCyan }
                GradientStop { position: 0.55; color: theme.accentBlue }
                GradientStop { position: 1.0; color: Qt.darker(theme.accentBlue, 1.5) }
            }

            Grid {
                anchors.centerIn: parent
                columns: 2
                spacing: Math.max(1, orb.width * 0.04)

                Repeater {
                    model: [theme.signalNegative, theme.signalPositive, theme.accentCyan, theme.signalWarning]

                    Rectangle {
                        width: orb.width * 0.2
                        height: width
                        radius: width * 0.25
                        color: modelData
                        border.width: 1
                        border.color: Qt.lighter(modelData, 1.4)
                    }
                }
            }

            Rectangle {
                x: orb.width * 0.14
                y: orb.height * 0.05
                width: orb.width * 0.72
                height: orb.height * 0.45
                radius: height / 2
                opacity: orb.isLit ? 0.6 : 0.45
                gradient: Gradient {
                    GradientStop { position: 0.0; color: theme.onAccent }
                    GradientStop { position: 1.0; color: "transparent" }
                }
            }
        }

        MouseArea {
            id: pointer
            anchors.fill: parent
            hoverEnabled: true
            onClicked: root.expanded = !root.expanded
        }
    }

    fullRepresentation: Item {
        Layout.preferredWidth: 620
        Layout.preferredHeight: 470
        Layout.minimumWidth: 480
        Layout.minimumHeight: 380

        Rectangle {
            anchors.fill: parent
            radius: 18
            color: theme.view
            border.width: 1
            border.color: theme.glassHighlight
            clip: true

            Rectangle {
                id: header
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.top: parent.top
                height: 64
                radius: 18
                gradient: Gradient {
                    GradientStop { position: 0.0; color: theme.accentCyan }
                    GradientStop { position: 1.0; color: theme.accentBlue }
                }

                Rectangle {
                    anchors.left: parent.left
                    anchors.right: parent.right
                    anchors.top: parent.top
                    anchors.margins: 2
                    height: parent.height / 2
                    radius: 16
                    gradient: Gradient {
                        GradientStop { position: 0.0; color: theme.glassHighlight }
                        GradientStop { position: 1.0; color: "transparent" }
                    }
                }

                Row {
                    anchors.left: parent.left
                    anchors.leftMargin: 16
                    anchors.verticalCenter: parent.verticalCenter
                    spacing: 10

                    Kirigami.Avatar {
                        width: 38
                        height: 38
                        source: currentUser.faceIconUrl
                        name: currentUser.fullName
                    }

                    Text {
                        anchors.verticalCenter: parent.verticalCenter
                        text: currentUser.fullName.length > 0 ? currentUser.fullName : currentUser.loginName
                        color: theme.onAccent
                        font.family: theme.fontUi
                        font.pixelSize: 16
                        font.bold: true
                    }
                }

                QQC2.TextField {
                    id: searchField
                    anchors.right: parent.right
                    anchors.rightMargin: 16
                    anchors.verticalCenter: parent.verticalCenter
                    width: 230
                    placeholderText: "搜索 · Search…"
                    color: theme.text
                    font.family: theme.fontUi
                    focus: true
                    text: root.searchText
                    onTextChanged: root.searchText = text
                    Keys.onReturnPressed: root.launch(root.gridModel, 0)
                    Keys.onEscapePressed: root.expanded = false
                    background: Rectangle {
                        radius: height / 2
                        color: theme.view
                        border.width: 1
                        border.color: searchField.activeFocus ? theme.accentCyan : theme.glassHighlight
                    }
                }
            }

            ListView {
                id: categories
                anchors.left: parent.left
                anchors.top: header.bottom
                anchors.bottom: footer.top
                anchors.margins: 10
                width: 190
                clip: true
                spacing: 2
                model: rootModel
                currentIndex: root.categoryIndex
                visible: !root.isSearching

                delegate: Rectangle {
                    required property int index
                    required property var model
                    width: ListView.view.width
                    height: 30
                    radius: 8
                    border.width: index === root.categoryIndex ? 1 : 0
                    border.color: theme.glassHighlight
                    gradient: Gradient {
                        GradientStop { position: 0.0; color: index === root.categoryIndex ? theme.accentCyan : (categoryPointer.containsMouse ? theme.glassHighlight : "transparent") }
                        GradientStop { position: 1.0; color: index === root.categoryIndex ? theme.accentBlue : "transparent" }
                    }

                    Row {
                        anchors.left: parent.left
                        anchors.leftMargin: 8
                        anchors.verticalCenter: parent.verticalCenter
                        spacing: 8

                        Kirigami.Icon {
                            width: 18
                            height: 18
                            source: model.decoration
                        }

                        Text {
                            anchors.verticalCenter: parent.verticalCenter
                            text: model.display
                            color: index === root.categoryIndex ? theme.onAccent : theme.text
                            font.family: theme.fontUi
                            font.pixelSize: 12
                            font.bold: index === root.categoryIndex
                        }
                    }

                    MouseArea {
                        id: categoryPointer
                        anchors.fill: parent
                        hoverEnabled: true
                        onClicked: root.categoryIndex = index
                        onContainsMouseChanged: {
                            if (containsMouse) {
                                root.categoryIndex = index;
                            }
                        }
                    }
                }
            }

            Rectangle {
                anchors.left: root.isSearching ? parent.left : categories.right
                anchors.right: parent.right
                anchors.top: header.bottom
                anchors.bottom: footer.top
                anchors.margins: 10
                radius: 12
                color: theme.glassSurface
                border.width: 1
                border.color: theme.glassHighlight

                GridView {
                    id: grid
                    anchors.fill: parent
                    anchors.margins: 6
                    clip: true
                    cellWidth: Math.floor(width / Math.max(1, Math.floor(width / 100)))
                    cellHeight: 92
                    model: root.gridModel

                    delegate: Item {
                        required property int index
                        required property var model
                        width: grid.cellWidth
                        height: grid.cellHeight

                        Rectangle {
                            anchors.fill: parent
                            anchors.margins: 3
                            radius: 10
                            color: appPointer.containsMouse ? theme.glassHighlight : "transparent"
                            border.width: appPointer.containsMouse ? 1 : 0
                            border.color: theme.accentCyan
                        }

                        Column {
                            anchors.centerIn: parent
                            width: parent.width - 10
                            spacing: 4

                            Kirigami.Icon {
                                anchors.horizontalCenter: parent.horizontalCenter
                                width: 44
                                height: 44
                                source: model.decoration
                            }

                            Text {
                                width: parent.width
                                horizontalAlignment: Text.AlignHCenter
                                text: model.display
                                color: theme.text
                                elide: Text.ElideRight
                                maximumLineCount: 2
                                wrapMode: Text.Wrap
                                font.family: theme.fontUi
                                font.pixelSize: 11
                            }
                        }

                        MouseArea {
                            id: appPointer
                            anchors.fill: parent
                            hoverEnabled: true
                            cursorShape: Qt.PointingHandCursor
                            onClicked: root.launch(grid.model, index)
                        }
                    }
                }
            }

            Rectangle {
                id: footer
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.bottom: parent.bottom
                height: 44
                color: theme.header

                Text {
                    anchors.left: parent.left
                    anchors.leftMargin: 18
                    anchors.verticalCenter: parent.verticalCenter
                    text: "应用 · Applications"
                    color: theme.text
                    font.family: theme.fontCjk
                    font.pixelSize: 12
                    font.bold: true
                }

                Row {
                    anchors.right: parent.right
                    anchors.rightMargin: 12
                    anchors.verticalCenter: parent.verticalCenter
                    spacing: 6

                    Repeater {
                        model: [
                            { label: "Sleep", icon: "system-suspend", command: "systemctl suspend" },
                            { label: "Restart", icon: "system-reboot", command: "qdbus6 org.kde.LogoutPrompt /LogoutPrompt promptReboot" },
                            { label: "Shut Down", icon: "system-shutdown", command: "qdbus6 org.kde.LogoutPrompt /LogoutPrompt promptShutDown" },
                            { label: "Leave", icon: "system-log-out", command: "qdbus6 org.kde.LogoutPrompt /LogoutPrompt promptAll" }
                        ]

                        Rectangle {
                            width: powerRow.implicitWidth + 16
                            height: 28
                            radius: 14
                            color: powerPointer.containsMouse ? theme.glassHighlight : "transparent"
                            border.width: 1
                            border.color: powerPointer.containsMouse ? theme.accentCyan : "transparent"

                            Row {
                                id: powerRow
                                anchors.centerIn: parent
                                spacing: 5

                                Kirigami.Icon {
                                    width: 16
                                    height: 16
                                    source: modelData.icon
                                }

                                Text {
                                    anchors.verticalCenter: parent.verticalCenter
                                    text: modelData.label
                                    color: theme.text
                                    font.family: theme.fontUi
                                    font.pixelSize: 11
                                }
                            }

                            MouseArea {
                                id: powerPointer
                                anchors.fill: parent
                                hoverEnabled: true
                                onClicked: root.runCommand(modelData.command)
                            }
                        }
                    }
                }
            }
        }
    }
}
