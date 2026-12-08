var desktopList = desktops();
for (var desktopIndex = 0; desktopIndex < desktopList.length; desktopIndex++) {
    desktopList[desktopIndex].wallpaperPlugin = "org.kde.image";
}

var topBar = new Panel;
topBar.location = "top";
topBar.height = Math.round(gridUnit * 1.6);
topBar.floating = true;
topBar.lengthMode = "fill";
topBar.hiding = "none";

var workspaces = topBar.addWidget("org.kde.plasma.pager");
workspaces.currentConfigGroup = ["General"];
workspaces.writeConfig("displayedText", "Number");
workspaces.writeConfig("showWindowIcons", false);

topBar.addWidget("org.kde.plasma.panelspacer");

var clock = topBar.addWidget("org.kde.plasma.digitalclock");
clock.currentConfigGroup = ["Appearance"];
clock.writeConfig("showDate", true);
clock.writeConfig("dateDisplayFormat", "BesideTime");
clock.writeConfig("dateFormat", "isoDate");
clock.writeConfig("use24hFormat", 2);
clock.writeConfig("autoFontAndSize", false);
clock.writeConfig("fontFamily", "ShureTechMono Nerd Font");
clock.writeConfig("fontWeight", 500);

topBar.addWidget("org.kde.plasma.panelspacer");
topBar.addWidget("org.kde.plasma.systemtray");

var dock = new Panel;
dock.location = "bottom";
dock.height = Math.round(gridUnit * 3.2);
dock.floating = true;
dock.alignment = "center";
dock.lengthMode = "fit";
dock.hiding = "dodgewindows";

var launcher = dock.addWidget("org.kde.plasma.kickoff");
launcher.currentConfigGroup = ["General"];
launcher.writeConfig("icon", "cyberrice-launcher");
launcher.writeConfig("favoritesDisplay", 0);

var taskList = dock.addWidget("org.kde.plasma.icontasks");
taskList.currentConfigGroup = ["General"];
taskList.writeConfig("launchers", [
    "applications:org.kde.dolphin.desktop",
    "applications:org.kde.konsole.desktop",
    "applications:firefox.desktop",
    "applications:systemsettings.desktop"
]);
taskList.writeConfig("iconSpacing", 2);
taskList.writeConfig("maxStripes", 1);
