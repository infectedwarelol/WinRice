import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.plasma.plasmoid
import org.kde.plasma.core as PlasmaCore
import org.kde.plasma.plasma5support as P5Support
import org.kde.plasma.private.kicker as Kicker
import org.kde.kirigami as Kirigami
import org.kde.coreaddons as KCoreAddons
import org.kde.kitemmodels as KItemModels

PlasmoidItem {
    id: root

    property int categoryIndex: 0
    property string searchText: ""
    property bool isBrowsingCategory: false
    readonly property bool isSearching: searchText.length > 0
    readonly property var gridModel: isSearching
        ? (runnerModel.count > 0 ? runnerModel.modelForRow(0) : null)
        : rootModel.modelForRow(categoryIndex)

    preferredRepresentation: compactRepresentation
    Plasmoid.icon: "start-here"
    switchWidth: Kirigami.Units.gridUnit * 30
    switchHeight: Kirigami.Units.gridUnit * 24

    onExpandedChanged: {
        if (!root.expanded) {
            searchText = "";
            isBrowsingCategory = false;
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

    WinTheme { id: theme }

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

    KItemModels.KSortFilterProxyModel {
        id: categoryModel
        sourceModel: rootModel
        filterRowCallback: (sourceRow, sourceParent) => !!rootModel.data(rootModel.index(sourceRow, 0, sourceParent), Qt.DisplayRole)
    }

    Kicker.RunnerModel {
        id: runnerModel
        appletInterface: root
        mergeResults: true
        runners: ["krunner_services", "krunner_systemsettings", "calculator", "baloosearch"]
        favoritesModel: rootModel.favoritesModel
        Component.onCompleted: warmUpTimer.start()
    }

    onSearchTextChanged: {
        if (searchText.length === 0) {
            searchDebounce.stop();
            runnerModel.query = "";
        } else {
            searchDebounce.restart();
        }
    }

    Timer {
        id: searchDebounce
        interval: 90
        onTriggered: runnerModel.query = root.searchText
    }

    Timer {
        id: warmUpTimer
        interval: 3000
        onTriggered: {
            runnerModel.query = "a";
            warmUpClear.start();
        }
    }

    Timer {
        id: warmUpClear
        interval: 1500
        onTriggered: {
            if (root.searchText.length === 0) {
                runnerModel.query = "";
            }
        }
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

        Kirigami.Icon {
            id: orb
            anchors.centerIn: parent
            width: Math.min(parent.height - 2, 38)
            height: width
            source: "start-here"
            active: root.expanded || pointer.containsMouse
        }

        MouseArea {
            id: pointer
            anchors.fill: parent
            hoverEnabled: true
            onClicked: root.expanded = !root.expanded
        }
    }

    fullRepresentation: Item {
        Layout.preferredWidth: 500
        Layout.preferredHeight: 520
        Layout.minimumWidth: 460
        Layout.minimumHeight: 460

        Rectangle {
            anchors.fill: parent
            radius: 8
            border.width: 1
            border.color: Qt.darker(theme.accentBlue, 1.6)
            gradient: Gradient {
                GradientStop { position: 0.0; color: theme.accentBlue }
                GradientStop { position: 1.0; color: Qt.darker(theme.accentBlue, 1.8) }
            }

            Rectangle {
                id: leftPane
                x: 8
                y: 8
                width: 290
                height: parent.height - 16
                radius: 4
                color: theme.paper
                border.width: 1
                border.color: Qt.darker(theme.accentBlue, 1.3)

                ListView {
                    id: programList
                    anchors.left: parent.left
                    anchors.right: parent.right
                    anchors.top: parent.top
                    anchors.bottom: allPrograms.top
                    anchors.margins: 6
                    clip: true
                    spacing: 1
                    model: root.isSearching || root.isBrowsingCategory ? root.gridModel : categoryModel

                    delegate: Rectangle {
                        required property int index
                        required property var model
                        width: ListView.view.width
                        height: 38
                        radius: 3
                        color: rowPointer.containsMouse ? Qt.lighter(theme.accentCyan, 1.6) : "transparent"
                        border.width: rowPointer.containsMouse ? 1 : 0
                        border.color: theme.accentCyan

                        Row {
                            anchors.left: parent.left
                            anchors.leftMargin: 6
                            anchors.verticalCenter: parent.verticalCenter
                            spacing: 8

                            Kirigami.Icon {
                                width: 30
                                height: 30
                                source: model.decoration
                            }

                            Text {
                                anchors.verticalCenter: parent.verticalCenter
                                width: programList.width - 60
                                elide: Text.ElideRight
                                text: model.display
                                color: theme.paperInk
                                font.family: theme.fontUi
                                font.pixelSize: 12
                            }
                        }

                        MouseArea {
                            id: rowPointer
                            anchors.fill: parent
                            hoverEnabled: true
                            onClicked: {
                                if (root.isSearching || root.isBrowsingCategory) {
                                    root.launch(root.gridModel, index);
                                } else {
                                    root.categoryIndex = categoryModel.mapToSource(categoryModel.index(index, 0)).row;
                                    root.isBrowsingCategory = true;
                                }
                            }
                        }
                    }
                }

                Rectangle {
                    id: allPrograms
                    anchors.left: parent.left
                    anchors.right: parent.right
                    anchors.bottom: search.top
                    anchors.margins: 6
                    height: 30
                    radius: 3
                    color: allPointer.containsMouse ? Qt.lighter(theme.accentCyan, 1.6) : "transparent"

                    Rectangle {
                        anchors.left: parent.left
                        anchors.right: parent.right
                        anchors.top: parent.top
                        height: 1
                        color: theme.paperLine
                    }

                    Text {
                        anchors.left: parent.left
                        anchors.leftMargin: 10
                        anchors.verticalCenter: parent.verticalCenter
                        text: root.isBrowsingCategory || root.isSearching ? "◀  Back" : "▶  All Programs"
                        color: theme.paperInk
                        font.family: theme.fontUi
                        font.pixelSize: 12
                        font.bold: true
                    }

                    MouseArea {
                        id: allPointer
                        anchors.fill: parent
                        hoverEnabled: true
                        onClicked: {
                            root.isBrowsingCategory = false;
                            root.searchText = "";
                        }
                    }
                }

                QQC2.TextField {
                    id: search
                    anchors.left: parent.left
                    anchors.right: parent.right
                    anchors.bottom: parent.bottom
                    anchors.margins: 8
                    height: 28
                    focus: true
                    placeholderText: "Search programs and files"
                    Component.onCompleted: Qt.callLater(forceActiveFocus)

                    Connections {
                        target: root
                        function onExpandedChanged() {
                            if (root.expanded) {
                                Qt.callLater(search.forceActiveFocus);
                            }
                        }
                    }

                    text: root.searchText
                    onTextChanged: root.searchText = text
                    font.family: theme.fontUi
                    color: theme.paperInk
                    background: Rectangle {
                        radius: 3
                        color: theme.paper
                        border.width: 1
                        border.color: search.activeFocus ? theme.accentCyan : theme.paperLine
                    }
                    Keys.onReturnPressed: root.launch(root.gridModel, 0)
                }
            }

            Column {
                anchors.left: leftPane.right
                anchors.leftMargin: 10
                anchors.right: parent.right
                anchors.rightMargin: 8
                anchors.top: parent.top
                anchors.topMargin: 14
                spacing: 2

                Rectangle {
                    anchors.horizontalCenter: parent.horizontalCenter
                    width: 64
                    height: 64
                    radius: 6
                    border.width: 2
                    border.color: theme.onAccent
                    gradient: Gradient {
                        GradientStop { position: 0.0; color: theme.accentCyan }
                        GradientStop { position: 1.0; color: theme.accentBlue }
                    }

                    Image {
                        id: userPicture
                        anchors.fill: parent
                        anchors.margins: 2
                        cache: false
                        asynchronous: true
                        fillMode: Image.PreserveAspectCrop
                        source: Plasmoid.expanded && currentUser.faceIconUrl.toString().length > 0 ? currentUser.faceIconUrl + "?" + Date.now() : currentUser.faceIconUrl
                    }

                    Text {
                        anchors.centerIn: parent
                        visible: userPicture.status !== Image.Ready
                        text: currentUser.loginName.charAt(0).toUpperCase()
                        color: theme.onAccent
                        font.family: theme.fontUi
                        font.pixelSize: 30
                        font.bold: true
                    }
                }

                Item { width: 1; height: 10 }

                Repeater {
                    model: [
                        { label: currentUser.loginName, command: "sh -c 'xdg-open \"$HOME\"'" },
                        { label: "Documents", command: "sh -c 'xdg-open \"$(xdg-user-dir DOCUMENTS)\"'" },
                        { label: "Pictures", command: "sh -c 'xdg-open \"$(xdg-user-dir PICTURES)\"'" },
                        { label: "Music", command: "sh -c 'xdg-open \"$(xdg-user-dir MUSIC)\"'" },
                        { label: "Downloads", command: "sh -c 'xdg-open \"$(xdg-user-dir DOWNLOAD)\"'" },
                        { label: "Computer", command: "xdg-open /" },
                        { label: "Control Panel", command: "systemsettings" },
                        { label: "Terminal", command: "ghostty" }
                    ]

                    Rectangle {
                        width: parent.width
                        height: 30
                        radius: 3
                        color: linkPointer.containsMouse ? Qt.rgba(theme.onAccent.r, theme.onAccent.g, theme.onAccent.b, 0.18) : "transparent"
                        border.width: linkPointer.containsMouse ? 1 : 0
                        border.color: Qt.rgba(theme.onAccent.r, theme.onAccent.g, theme.onAccent.b, 0.4)

                        Text {
                            anchors.left: parent.left
                            anchors.leftMargin: 10
                            anchors.verticalCenter: parent.verticalCenter
                            text: modelData.label
                            color: theme.onAccent
                            font.family: theme.fontUi
                            font.pixelSize: 12
                        }

                        MouseArea {
                            id: linkPointer
                            anchors.fill: parent
                            hoverEnabled: true
                            onClicked: root.runCommand(modelData.command)
                        }
                    }
                }
            }

            Row {
                anchors.right: parent.right
                anchors.rightMargin: 12
                anchors.bottom: parent.bottom
                anchors.bottomMargin: 10
                spacing: 2

                Repeater {
                    model: [
                        { label: "Shut down", command: "qdbus6 org.kde.LogoutPrompt /LogoutPrompt promptShutDown" },
                        { label: "▸", command: "qdbus6 org.kde.LogoutPrompt /LogoutPrompt promptAll" }
                    ]

                    Rectangle {
                        width: modelData.label === "▸" ? 22 : 84
                        height: 26
                        radius: 3
                        border.width: 1
                        border.color: Qt.darker(theme.accentBlue, 1.8)
                        gradient: Gradient {
                            GradientStop { position: 0.0; color: shutPointer.containsMouse ? theme.accentCyan : Qt.lighter(theme.accentBlue, 1.3) }
                            GradientStop { position: 1.0; color: Qt.darker(theme.accentBlue, 1.3) }
                        }

                        Text {
                            anchors.centerIn: parent
                            text: modelData.label
                            color: theme.onAccent
                            font.family: theme.fontUi
                            font.pixelSize: 12
                        }

                        MouseArea {
                            id: shutPointer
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
