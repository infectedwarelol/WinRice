const designWidth = 1920;
const designHeight = 1080;
const widgets = [
    { plugin: "org.cyberrice.clock", x: 56, y: 64, width: 340, height: 200 },
    { plugin: "org.cyberrice.weather", x: 840, y: 52, width: 240, height: 340 },
    { plugin: "org.cyberrice.notepad", x: 1600, y: 70, width: 250, height: 360 },
    { plugin: "org.cyberrice.mp3", x: 90, y: 330, width: 210, height: 390 },
    { plugin: "org.cyberrice.console", x: 480, y: 560, width: 920, height: 400 }
];

const desktopsArray = desktopsForActivity(currentActivity());
for (let desktopIndex = 0; desktopIndex < desktopsArray.length; desktopIndex++) {
    const desktop = desktopsArray[desktopIndex];
    desktop.wallpaperPlugin = "org.kde.image";
    if (desktopIndex !== 0) {
        continue;
    }
    const geometry = screenGeometry(desktop.screen);
    const scaleX = geometry.width / designWidth;
    const scaleY = geometry.height / designHeight;
    const scale = Math.min(scaleX, scaleY);
    for (const widget of widgets) {
        desktop.addWidget(
            widget.plugin,
            Math.round(widget.x * scaleX),
            Math.round(widget.y * scaleY),
            Math.round(widget.width * scale),
            Math.round(widget.height * scale)
        );
    }
}

const panel = new Panel;
panel.location = "top";
panel.height = 30;
panel.addWidget("org.cyberrice.launcher");
panel.addWidget("org.cyberrice.pager");
panel.addWidget("org.kde.plasma.panelspacer");
panel.addWidget("org.kde.plasma.systemtray");
panel.addWidget("org.cyberrice.power");
