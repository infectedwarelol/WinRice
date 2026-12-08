const desktopsArray = desktopsForActivity(currentActivity());
for (const desktop of desktopsArray) {
    desktop.wallpaperPlugin = "org.kde.image";
}

const taskbar = new Panel;
taskbar.location = "bottom";
taskbar.height = 40;
taskbar.floating = false;
taskbar.opacity = "translucent";
taskbar.addWidget("org.cyberrice.launcher");
const tasks = taskbar.addWidget("org.kde.plasma.icontasks");
tasks.currentConfigGroup = ["General"];
tasks.writeConfig("launchers", [
    "preferred://browser",
    "preferred://filemanager",
    "applications:com.mitchellh.ghostty.desktop"
]);
taskbar.addWidget("org.cyberrice.stats");
taskbar.addWidget("org.kde.plasma.systemtray");
const clock = taskbar.addWidget("org.kde.plasma.digitalclock");
clock.currentConfigGroup = ["Appearance"];
clock.writeConfig("showDate", true);
clock.writeConfig("dateDisplayFormat", "BelowTime");
clock.writeConfig("dateFormat", "shortDate");
taskbar.addWidget("org.kde.plasma.showdesktop");
