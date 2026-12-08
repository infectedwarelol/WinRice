import QtQuick
import QtQuick.Layouts
import org.kde.plasma.plasmoid
import org.kde.plasma.core as PlasmaCore
import org.kde.plasma.plasma5support as P5Support
import org.kde.kirigami as Kirigami

PlasmoidItem {
    id: root

    preferredRepresentation: fullRepresentation
    Plasmoid.backgroundHints: PlasmaCore.Types.NoBackground

    CyberTheme { id: theme }

    P5Support.DataSource {
        id: executable
        engine: "executable"
        connectedSources: []
        onNewData: (source, data) => disconnectSource(source)
    }

    fullRepresentation: Item {
        Layout.minimumWidth: button.width + 8
        Layout.preferredWidth: button.width + 8

        GlossyButton {
            id: button
            anchors.centerIn: parent
            width: Math.min(root.height - 6, 24)
            height: width
            cyber: theme
            onClicked: executable.connectSource("qdbus6 org.kde.LogoutPrompt /LogoutPrompt promptAll")
        }

        Kirigami.Icon {
            anchors.centerIn: button
            width: button.width * 0.62
            height: width
            source: "system-shutdown"
            color: theme.onAccent
            isMask: true
        }
    }
}
