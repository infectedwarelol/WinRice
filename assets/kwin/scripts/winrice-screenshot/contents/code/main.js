registerShortcut("WinRice Region Screenshot", "WinRice: Region Screenshot", "Meta+Shift+S", function () {
    callDBus("org.kde.Spectacle", "/", "org.kde.Spectacle", "RectangularRegion", 0);
});
