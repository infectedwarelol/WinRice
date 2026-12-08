const desktopsArray = desktopsForActivity(currentActivity());
for (const desktop of desktopsArray) {
    desktop.wallpaperPlugin = "org.kde.image";
}

const taskbar = new Panel;
taskbar.location = "bottom";
taskbar.height = 40;
taskbar.floating = false;
taskbar.opacity = "translucent";
taskbar.addWidget("org.winrice.launcher");
const tasks = taskbar.addWidget("org.kde.plasma.icontasks");
tasks.currentConfigGroup = ["General"];
tasks.writeConfig("launchers", [
    "preferred://browser",
    "preferred://filemanager",
    "applications:com.mitchellh.ghostty.desktop"
]);
tasks.writeConfig("showToolTips", false);
tasks.writeConfig("iconSpacing", 2);
tasks.writeConfig("sortingStrategy", 1);
tasks.writeConfig("separateLaunchers", false);
taskbar.addWidget("org.winrice.stats");
taskbar.addWidget("org.kde.plasma.systemtray");
const clock = taskbar.addWidget("org.kde.plasma.digitalclock");
clock.currentConfigGroup = ["Appearance"];
clock.writeConfig("showDate", true);
clock.writeConfig("dateDisplayFormat", "BelowTime");
clock.writeConfig("dateFormat", "shortDate");
clock.writeConfig("autoFontAndSize", false);
clock.writeConfig("fontFamily", "Inter");
clock.writeConfig("fontSize", 9);
clock.writeConfig("fontWeight", 400);
taskbar.addWidget("org.kde.plasma.showdesktop");
