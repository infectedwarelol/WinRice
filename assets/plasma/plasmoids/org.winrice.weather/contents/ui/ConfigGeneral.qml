import QtQuick
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import QtQuick.Layouts
import org.kde.kcmutils as KCM

KCM.SimpleKCM {
    property alias cfg_source: sourceField.text

    Kirigami.FormLayout {
        QQC2.TextField {
            id: sourceField
            Kirigami.FormData.label: "Weather source:"
            placeholderText: "bbcukmet|weather|London, United Kingdom|2643743"
        }

        QQC2.Label {
            Layout.maximumWidth: Kirigami.Units.gridUnit * 24
            wrapMode: Text.WordWrap
            text: "Use the provider|weather|place|id string from the stock Plasma weather widget. Leave empty to show the labeled placeholder."
        }
    }
}
