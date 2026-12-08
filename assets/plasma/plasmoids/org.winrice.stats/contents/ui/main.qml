import QtQuick
import QtQuick.Layouts
import org.kde.plasma.plasmoid
import org.kde.plasma.core as PlasmaCore
import org.kde.plasma.plasma5support as P5Support

PlasmoidItem {
    id: root

    readonly property string probeCommand: "sh -c 'awk \"/^cpu /{print \\\"cpu\\\", \\$5+\\$6, \\$2+\\$3+\\$4+\\$5+\\$6+\\$7+\\$8+\\$9}\" /proc/stat; awk \"/^MemTotal:/{t=\\$2}/^MemAvailable:/{a=\\$2}END{print \\\"mem\\\", t-a, t}\" /proc/meminfo; for zone in /sys/class/hwmon/hwmon*; do case $(cat $zone/name 2>/dev/null) in k10temp|coretemp|zenpower) echo temp $(cat $zone/temp1_input); break;; esac; done; for supply in /sys/class/power_supply/*; do [ \"$(cat $supply/type 2>/dev/null)\" = Battery ] && echo battery $(cat $supply/capacity) && break; done; true'"
    property real previousIdle: 0
    property real previousTotal: 0
    property int cpuPercent: 0
    property string memoryText: ""
    property int memoryPercent: 0
    property int temperature: -1
    property int battery: -1

    preferredRepresentation: compactRepresentation
    activationTogglesExpanded: false
    Plasmoid.backgroundHints: PlasmaCore.Types.NoBackground

    WinTheme { id: theme }

    function formatKibibytes(kibibytes) {
        return kibibytes < 1048576
            ? Math.round(kibibytes / 1024) + "M"
            : (kibibytes / 1048576).toFixed(1) + "G";
    }

    function parseProbe(output) {
        for (const line of output.split("\n")) {
            const fields = line.trim().split(/\s+/);
            switch (fields[0]) {
            case "cpu": {
                const idle = Number(fields[1]);
                const total = Number(fields[2]);
                const totalDelta = total - previousTotal;
                if (previousTotal > 0 && totalDelta > 0) {
                    cpuPercent = Math.round(100 * (1 - (idle - previousIdle) / totalDelta));
                }
                previousIdle = idle;
                previousTotal = total;
                break;
            }
            case "mem": {
                const used = Number(fields[1]);
                const total = Number(fields[2]);
                if (total > 0) {
                    memoryText = formatKibibytes(used) + "/" + formatKibibytes(total);
                    memoryPercent = Math.round(100 * used / total);
                }
                break;
            }
            case "temp":
                temperature = Math.round(Number(fields[1]) / 1000);
                break;
            case "battery":
                battery = Number(fields[1]);
                break;
            }
        }
    }

    function levelColor(value, warning, critical) {
        if (value >= critical) {
            return theme.signalNegative;
        }
        return value >= warning ? theme.signalWarning : theme.accentBlue;
    }

    P5Support.DataSource {
        id: probe
        engine: "executable"
        interval: 3000
        connectedSources: [root.probeCommand]
        onNewData: (source, data) => root.parseProbe(data["stdout"] || "")
    }

    P5Support.DataSource {
        id: launcher
        engine: "executable"
        onNewData: source => disconnectSource(source)
    }

    function openSystemMonitor() {
        launcher.connectSource("plasma-systemmonitor");
    }

    compactRepresentation: Item {
        Layout.minimumWidth: pills.implicitWidth + 8
        Layout.preferredWidth: pills.implicitWidth + 8

        MouseArea {
            anchors.fill: parent
            cursorShape: Qt.PointingHandCursor
            onClicked: root.openSystemMonitor()
        }

        Row {
            id: pills
            anchors.centerIn: parent
            spacing: 5

            Repeater {
                model: [
                    { label: "CPU", text: root.cpuPercent + "%", tint: root.levelColor(root.cpuPercent, 70, 90), visible: true },
                    { label: "RAM", text: root.memoryText, tint: root.levelColor(root.memoryPercent, 75, 90), visible: root.memoryText !== "" },
                    { label: "TMP", text: root.temperature + "°", tint: root.levelColor(root.temperature, 75, 88), visible: root.temperature >= 0 },
                    { label: "BAT", text: root.battery + "%", tint: root.levelColor(100 - root.battery, 80, 90), visible: root.battery >= 0 }
                ]

                Rectangle {
                    visible: modelData.visible
                    anchors.verticalCenter: parent.verticalCenter
                    width: content.implicitWidth + 16
                    height: Math.min(root.height - 8, 20)
                    radius: height / 2
                    border.width: 1
                    border.color: Qt.darker(modelData.tint, 1.25)
                    gradient: Gradient {
                        GradientStop { position: 0.0; color: Qt.lighter(modelData.tint, 1.35) }
                        GradientStop { position: 0.5; color: modelData.tint }
                        GradientStop { position: 1.0; color: Qt.darker(modelData.tint, 1.1) }
                    }

                    Row {
                        id: content
                        anchors.centerIn: parent
                        spacing: 4

                        Text {
                            anchors.verticalCenter: parent.verticalCenter
                            text: modelData.label
                            color: theme.onAccent
                            font.family: theme.fontUi
                            font.pixelSize: 9
                            font.bold: true
                        }

                        Text {
                            anchors.verticalCenter: parent.verticalCenter
                            text: modelData.text
                            color: theme.onAccent
                            font.family: theme.fontMono
                            font.pixelSize: 11
                        }
                    }
                }
            }
        }
    }
}
