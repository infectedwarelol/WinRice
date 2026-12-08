import QtQuick
import QtQuick.Layouts
import org.kde.plasma.plasmoid
import org.kde.plasma.core as PlasmaCore
import org.kde.plasma.plasma5support as P5Support
import org.kde.taskmanager as TaskManager
import "ChineseDate.js" as ChineseDate

PlasmoidItem {
    id: root

    preferredRepresentation: fullRepresentation
    Plasmoid.backgroundHints: PlasmaCore.Types.NoBackground

    CyberTheme { id: theme }

    TaskManager.VirtualDesktopInfo { id: desktops }

    P5Support.DataSource {
        id: executable
        engine: "executable"
        connectedSources: []
        onNewData: (source, data) => disconnectSource(source)
    }

    function activateDesktop(position) {
        const ids = desktops.desktopIds;
        if (ids.length === 0) {
            return;
        }
        const wrapped = ((position % ids.length) + ids.length) % ids.length;
        executable.connectSource("qdbus6 org.kde.KWin /KWin org.kde.KWin.setCurrentDesktop " + (wrapped + 1));
    }

    fullRepresentation: Item {
        Layout.minimumWidth: pills.implicitWidth + 8
        Layout.preferredWidth: pills.implicitWidth + 8

        Row {
            id: pills
            anchors.centerIn: parent
            spacing: 5

            Repeater {
                model: desktops.desktopIds

                Rectangle {
                    readonly property bool isCurrent: modelData === desktops.currentDesktop
                    anchors.verticalCenter: parent.verticalCenter
                    width: isCurrent ? 34 : 24
                    height: Math.min(root.height - 8, 18)
                    radius: height / 2
                    border.width: 1
                    border.color: theme.glassHighlight
                    gradient: Gradient {
                        GradientStop { position: 0.0; color: isCurrent ? theme.accentCyan : theme.glassHighlight }
                        GradientStop { position: 1.0; color: isCurrent ? theme.accentBlue : theme.glassSurface }
                    }

                    Behavior on width { NumberAnimation { duration: 140 } }

                    Text {
                        anchors.centerIn: parent
                        text: ChineseDate.numberHanzi(index + 1)
                        color: parent.isCurrent ? theme.onAccent : theme.text
                        font.family: theme.fontCjk
                        font.pixelSize: Math.max(8, parent.height * 0.62)
                        font.bold: parent.isCurrent
                    }

                    MouseArea {
                        anchors.fill: parent
                        cursorShape: Qt.PointingHandCursor
                        onClicked: root.activateDesktop(index)
                    }
                }
            }
        }

        WheelHandler {
            onWheel: event => {
                const ids = desktops.desktopIds;
                const current = ids.indexOf(desktops.currentDesktop);
                if (current < 0 || ids.length === 0) {
                    return;
                }
                const step = event.angleDelta.y < 0 ? 1 : -1;
                root.activateDesktop(current + step);
            }
        }
    }
}
