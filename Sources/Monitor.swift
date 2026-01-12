import Foundation
import AppKit

class DisplayMonitor {
    private let basePath: URL
    private let useStandard: Bool
    private let intervalSeconds: Int
    private let scalingMode: NSImageScaling

    init(basePath: URL, useStandard: Bool, intervalSeconds: Int, scalingMode: NSImageScaling) {
        self.basePath = basePath
        self.useStandard = useStandard
        self.intervalSeconds = intervalSeconds
        self.scalingMode = scalingMode
    }

    func updateWallpaper() throws {
        guard let display = Display.getPrimaryDisplay() else {
            throw WallpaperError.invalidPath("Failed to get primary display")
        }

        let aspectRatio = useStandard ? display.standardAspectRatio : display.aspectRatio
        print("Primary display aspect ratio: \(aspectRatio)")
        fflush(stdout)

        let wallpaperDir = basePath.appendingPathComponent(aspectRatio)
        print("Setting wallpaper directory: \(wallpaperDir.path)")
        fflush(stdout)

        try WallpaperManager.setWallpaperFolder(wallpaperDir, intervalSeconds: intervalSeconds, scalingMode: scalingMode)
        print("Wallpaper updated successfully")
        fflush(stdout)
    }

    func startMonitoring() {
        print("Listening for display configuration changes...")
        print("macOS will handle wallpaper rotation automatically")
        print("Press Ctrl+C to stop")
        fflush(stdout)

        // Initialize NSApplication if needed
        _ = NSApplication.shared

        // Register for display configuration changes
        // NOTE: Known issue - changing resolution on the current display does not
        // consistently trigger NSApplication.didChangeScreenParametersNotification
        // or may not result in wallpaper folder being updated. Connect/disconnect
        // events work reliably.
        NotificationCenter.default.addObserver(
            forName: NSApplication.didChangeScreenParametersNotification,
            object: nil,
            queue: .main
        ) { [weak self] _ in
            print("Display configuration changed, updating wallpaper...")
            fflush(stdout)
            do {
                try self?.updateWallpaper()
            } catch {
                print("Error updating wallpaper: \(error)")
            }
        }

        // Run the run loop
        RunLoop.main.run()
    }
}
