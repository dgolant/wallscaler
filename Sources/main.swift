import Foundation
import ArgumentParser
import AppKit

struct Wallscaler: ParsableCommand {
    static let configuration = CommandConfiguration(
        commandName: "wallscaler",
        abstract: "Daemon to set desktop wallpaper based on display aspect ratio"
    )

    @Argument(help: "Base path containing wallpaper subdirectories organized by aspect ratio")
    var wallpaperPath: String

    @Flag(name: .shortAndLong, help: "Round aspect ratios to nearest standard (16x9, 16x10, 4x3, 21x9, 32x9)")
    var standard: Bool = false

    @Option(name: .shortAndLong, help: "Wallpaper rotation interval in seconds")
    var interval: Int = 900

    @Flag(name: [.customShort("r"), .customLong("no-rotate")], help: "Disable automatic wallpaper rotation")
    var noRotate: Bool = false

    @Option(name: [.customShort("m"), .customLong("scaling")], help: "Wallpaper scaling mode: fill, fit, stretch, center, tile")
    var scaling: String = "center"

    func run() throws {
        print("Wallscaler daemon starting...")
        fflush(stdout)

        let basePath = URL(fileURLWithPath: wallpaperPath)
        print("Wallpaper base path: \(basePath.path)")

        if standard {
            print("Using standard aspect ratios (16x9, 16x10, 4x3, 21x9, 32x9)")
        }

        let rotationInterval = noRotate ? 0 : interval
        if !noRotate {
            print("Wallpaper rotation enabled: changing every \(interval) seconds (\(interval / 60) minutes)")
        }
        fflush(stdout)

        // Validate and parse scaling mode
        let scalingMode: NSImageScaling
        switch scaling.lowercased() {
        case "fill":
            scalingMode = NSImageScaling(rawValue: 3)! // ScaleProportionallyUpOrDown
        case "fit":
            scalingMode = NSImageScaling(rawValue: 0)! // ScaleProportionallyDown
        case "stretch":
            scalingMode = NSImageScaling(rawValue: 1)! // ScaleAxesIndependently
        case "center":
            scalingMode = NSImageScaling(rawValue: 2)! // NSImageScaleNone
        case "tile":
            // Tile is not directly supported by NSImageScaling, treat as center
            print("Note: Tile mode not fully supported, using center")
            scalingMode = NSImageScaling(rawValue: 2)! // NSImageScaleNone
        default:
            throw ValidationError("Invalid scaling mode '\(scaling)'. Valid options: fill, fit, stretch, center, tile")
        }

        // Create monitor
        let monitor = DisplayMonitor(
            basePath: basePath,
            useStandard: standard,
            intervalSeconds: rotationInterval,
            scalingMode: scalingMode
        )

        // Update wallpaper initially
        try monitor.updateWallpaper()
        fflush(stdout)

        // Start monitoring for display changes
        monitor.startMonitoring()
    }
}

Wallscaler.main()
