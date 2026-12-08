const desktopsArray = desktopsForActivity(currentActivity());
for (const desktop of desktopsArray) {
    desktop.wallpaperPlugin = "org.kde.image";
}

const panel = new Panel;
panel.location = "top";
panel.height = 30;
panel.floating = false;
panel.opacity = "translucent";
panel.addWidget("org.cyberrice.launcher");
panel.addWidget("org.kde.plasma.panelspacer");
panel.addWidget("org.cyberrice.stats");
panel.addWidget("org.kde.plasma.systemtray");
panel.addWidget("org.cyberrice.power");

const taskbar = new Panel;
taskbar.location = "bottom";
taskbar.height = 44;
taskbar.floating = false;
taskbar.opacity = "translucent";
taskbar.alignment = "center";
const tasks = taskbar.addWidget("org.kde.plasma.icontasks");
tasks.currentConfigGroup = ["General"];
tasks.writeConfig("launchers", ["applications:com.mitchellh.ghostty.desktop"]);
