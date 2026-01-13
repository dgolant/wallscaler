import Foundation
import AppKit
import CoreGraphics

class DisplayMonitor {
    private let basePath: URL
    private let useStandard: Bool
    private let intervalSeconds: Int
    private let scalingMode: NSImageScaling
    private var currentAspectRatio: String?
    private var currentResolution: (width: Int, height: Int)?

    init(basePath: URL, useStandard: Bool, intervalSeconds: Int, scalingMode: NSImageScaling) {
        self.basePath = basePath
        self.useStandard = useStandard
        self.intervalSeconds = intervalSeconds
        self.scalingMode = scalingMode
        self.currentAspectRatio = nil
        self.currentResolution = nil
    }

    func updateWallpaper() throws {
        guard let display = Display.getPrimaryDisplay() else {
            throw WallpaperError.invalidPath("Failed to get primary display")
        }

        let aspectRatio = useStandard ? display.standardAspectRatio : display.aspectRatio
        let newResolution = (width: display.width, height: display.height)

        // Check if resolution or aspect ratio changed
        let resolutionChanged = currentResolution == nil ||
                                currentResolution!.width != newResolution.width ||
                                currentResolution!.height != newResolution.height
        let aspectRatioChanged = currentAspectRatio == nil || currentAspectRatio != aspectRatio

        // If nothing changed, return silently
        if !resolutionChanged && !aspectRatioChanged {
            return
        }

        // Log the change
        if currentResolution == nil {
            print("Detected resolution: \(display.width)x\(display.height) -> aspect ratio: \(aspectRatio)")
            print("  → Initial aspect ratio: \(aspectRatio)")
        } else {
            print("Detected resolution: \(display.width)x\(display.height) -> aspect ratio: \(aspectRatio)")
            if resolutionChanged && aspectRatioChanged {
                print("  → Resolution changed: \(currentResolution!.width)x\(currentResolution!.height) → \(newResolution.width)x\(newResolution.height)")
                print("  → Aspect ratio changed: \(currentAspectRatio!) → \(aspectRatio)")
            } else if resolutionChanged {
                print("  → Resolution changed: \(currentResolution!.width)x\(currentResolution!.height) → \(newResolution.width)x\(newResolution.height)")
                print("  → Aspect ratio unchanged (\(aspectRatio)), no wallpaper switch needed")
            } else if aspectRatioChanged {
                print("  → Aspect ratio changed: \(currentAspectRatio!) → \(aspectRatio)")
            }
        }
        fflush(stdout)

        // Only update wallpaper folder if aspect ratio changed
        if aspectRatioChanged {
            let wallpaperDir = basePath.appendingPathComponent(aspectRatio)
            print("  → Switching wallpaper folder to: \(wallpaperDir.path)")
            fflush(stdout)

            try WallpaperManager.setWallpaperFolder(wallpaperDir, intervalSeconds: intervalSeconds, scalingMode: scalingMode)

            print("  → ✓ Wallpaper folder switched successfully")
            fflush(stdout)
        }

        // Update the stored values
        currentAspectRatio = aspectRatio
        currentResolution = newResolution
    }

    func startMonitoring() {
        print("Listening for display configuration changes...")
        print("macOS will handle wallpaper rotation automatically")
        print("Press Ctrl+C to stop")
        fflush(stdout)

        // Initialize NSApplication if needed
        _ = NSApplication.shared

        // Register for display configuration changes via NSApplication
        NotificationCenter.default.addObserver(
            forName: NSApplication.didChangeScreenParametersNotification,
            object: nil,
            queue: .main
        ) { [weak self] _ in
            print("\n[NSApplication Event] Display parameters changed")
            fflush(stdout)
            do {
                try self?.updateWallpaper()
            } catch {
                print("Error updating wallpaper: \(error)")
                fflush(stdout)
            }
        }

        // Register for system wake notifications (when MacBook lid opens)
        NSWorkspace.shared.notificationCenter.addObserver(
            forName: NSWorkspace.didWakeNotification,
            object: nil,
            queue: .main
        ) { [weak self] _ in
            print("\n[Wake Event] System woke from sleep (lid opened or system wake)")
            fflush(stdout)
            // Add a small delay to ensure display info is updated after wake
            DispatchQueue.main.asyncAfter(deadline: .now() + 0.5) {
                do {
                    try self?.updateWallpaper()
                } catch {
                    print("Error updating wallpaper: \(error)")
                    fflush(stdout)
                }
            }
        }

        // Register for screen unlock/wake notifications
        NotificationCenter.default.addObserver(
            forName: NSApplication.didBecomeActiveNotification,
            object: nil,
            queue: .main
        ) { [weak self] _ in
            print("\n[App Active Event] Application became active")
            fflush(stdout)
            do {
                try self?.updateWallpaper()
            } catch {
                print("Error updating wallpaper: \(error)")
                fflush(stdout)
            }
        }

        // Also register for Core Graphics display reconfiguration
        // This catches resolution changes more reliably
        let callback: CGDisplayReconfigurationCallBack = { _, flags, userInfo in
            guard let userInfo = userInfo else {
                print("\n[Core Graphics Event] No userInfo!")
                fflush(stdout)
                return
            }
            let monitor = Unmanaged<DisplayMonitor>.fromOpaque(userInfo).takeUnretainedValue()

            // Log all flags for debugging
            var flagDescriptions: [String] = []
            if flags.contains(.beginConfigurationFlag) { flagDescriptions.append("BeginConfig") }
            if flags.contains(.setModeFlag) { flagDescriptions.append("SetMode") }
            if flags.contains(.addFlag) { flagDescriptions.append("Add") }
            if flags.contains(.removeFlag) { flagDescriptions.append("Remove") }
            if flags.contains(.setMainFlag) { flagDescriptions.append("SetMain") }
            if flags.contains(.desktopShapeChangedFlag) { flagDescriptions.append("DesktopShapeChanged") }

            print("\n[Core Graphics Event] Flags: \(flagDescriptions.joined(separator: ", "))")
            fflush(stdout)

            // Only process after configuration is complete (not during begin)
            if !flags.contains(.beginConfigurationFlag) {
                // Add a small delay to ensure display info is updated
                DispatchQueue.main.asyncAfter(deadline: .now() + 0.2) {
                    do {
                        try monitor.updateWallpaper()
                    } catch {
                        print("Error updating wallpaper: \(error)")
                        fflush(stdout)
                    }
                }
            }
        }

        let userInfo = Unmanaged.passUnretained(self).toOpaque()
        let result = CGDisplayRegisterReconfigurationCallback(callback, userInfo)
        print("CGDisplayRegisterReconfigurationCallback result: \(result)")
        fflush(stdout)

        // Add a periodic timer as a fallback to check for resolution changes
        // This ensures we catch changes even if notifications don't fire
        Timer.scheduledTimer(withTimeInterval: 2.0, repeats: true) { [weak self] _ in
            // Silent check - only updates if aspect ratio actually changed
            do {
                try self?.updateWallpaper()
            } catch {
                // Silently ignore errors during periodic checks
            }
        }
        print("Started periodic display check (every 2 seconds)")
        fflush(stdout)

        print("Registered for display change notifications")
        fflush(stdout)

        // Run the run loop
        RunLoop.main.run()
    }
}
