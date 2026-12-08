const desktopsArray = desktopsForActivity(currentActivity());
for (const desktop of desktopsArray) {
    desktop.wallpaperPlugin = "org.kde.image";
}

const panel = new Panel;
panel.location = "top";
panel.height = 30;
panel.addWidget("org.cyberrice.launcher");
panel.addWidget("org.cyberrice.pager");
panel.addWidget("org.kde.plasma.panelspacer");
panel.addWidget("org.kde.plasma.systemtray");
panel.addWidget("org.cyberrice.power");
