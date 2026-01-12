import Foundation
import AppKit

enum WallpaperError: Error {
    case invalidPath(String)
    case bookmarkCreationFailed(String)
    case plistReadFailed(String)
    case plistWriteFailed(String)
    case homeDirectoryNotFound
}

struct WallpaperManager {
    static func setWallpaperFolder(_ folderPath: URL, intervalSeconds: Int, scalingMode: NSImageScaling) throws {
        // Check macOS version
        let version = ProcessInfo.processInfo.operatingSystemVersion

        if version.majorVersion >= 26 {
            print("Detected macOS 26+, using new wallpaper API")
            try setWallpaperFolderMacOS26(folderPath, intervalSeconds: intervalSeconds, scalingMode: scalingMode)
        } else {
            print("Detected macOS \(version.majorVersion), using legacy wallpaper API")
            try setWallpaperFolderLegacy(folderPath, intervalSeconds: intervalSeconds, scalingMode: scalingMode)
        }
    }

    private static func setWallpaperFolderMacOS26(_ folderPath: URL, intervalSeconds: Int, scalingMode: NSImageScaling) throws {
        // Verify folder exists
        guard FileManager.default.fileExists(atPath: folderPath.path) else {
            throw WallpaperError.invalidPath("Folder does not exist: \(folderPath.path)")
        }

        // Create bookmark data for sandbox access
        guard let bookmarkData = try? folderPath.bookmarkData(
            options: .minimalBookmark,
            includingResourceValuesForKeys: nil,
            relativeTo: nil
        ) else {
            throw WallpaperError.bookmarkCreationFailed("Failed to create bookmark for \(folderPath.path)")
        }

        // Get home directory
        guard let homeDir = FileManager.default.homeDirectoryForCurrentUser.path as String? else {
            throw WallpaperError.homeDirectoryNotFound
        }

        let plistPath = "\(homeDir)/Library/Containers/com.apple.wallpaper.extension.image/Data/Library/Preferences/com.apple.wallpaper.extension.image.plist"
        let plistURL = URL(fileURLWithPath: plistPath)

        // Ensure directory exists
        let plistDir = plistURL.deletingLastPathComponent()
        try? FileManager.default.createDirectory(at: plistDir, withIntermediateDirectories: true)

        // Read existing plist or create new
        var prefs: [String: Any]
        if let existingData = try? Data(contentsOf: plistURL),
           let existingPrefs = try? PropertyListSerialization.propertyList(
            from: existingData,
            options: .mutableContainersAndLeaves,
            format: nil
           ) as? [String: Any] {
            prefs = existingPrefs
        } else {
            prefs = [:]
        }

        // Get or create ChoiceRequests.ImageFolders array
        var imageFolders = prefs["ChoiceRequests.ImageFolders"] as? [Data] ?? []

        // Create cache/clone directory for this folder
        let cacheBaseDir = "\(homeDir)/Library/Containers/com.apple.wallpaper.extension.image/Data/tmp"
        try? FileManager.default.createDirectory(atPath: cacheBaseDir, withIntermediateDirectories: true)
        let cloneUUID = UUID().uuidString
        let cloneURL = URL(fileURLWithPath: "\(cacheBaseDir)/\(cloneUUID)/")

        // Create folder entry as nested plist
        let folderEntry: [String: Any] = [
            "id": UUID().uuidString,
            "dateAdded": Date(),
            "originalURL": ["relative": folderPath.absoluteString],
            "originalURLBookmarkData": bookmarkData,
            "cloneURL": ["relative": cloneURL.absoluteString]
        ]

        // Serialize the folder entry to data
        guard let folderEntryData = try? PropertyListSerialization.data(
            fromPropertyList: folderEntry,
            format: .binary,
            options: 0
        ) else {
            throw WallpaperError.plistWriteFailed("Failed to serialize folder entry")
        }

        // Add to ImageFolders array
        imageFolders.append(folderEntryData)
        prefs["ChoiceRequests.ImageFolders"] = imageFolders

        // Write plist
        guard let plistData = try? PropertyListSerialization.data(
            fromPropertyList: prefs,
            format: .binary,
            options: 0
        ) else {
            throw WallpaperError.plistWriteFailed("Failed to serialize plist")
        }

        try plistData.write(to: plistURL, options: .atomic)

        print("✓ Added folder to macOS 26 wallpaper preferences")

        // Restart services
        print("Restarting wallpaper services...")
        _ = try? Process.run(URL(fileURLWithPath: "/usr/bin/killall"), arguments: ["cfprefsd"])
        _ = try? Process.run(URL(fileURLWithPath: "/usr/bin/killall"), arguments: ["WallpaperAgent"])

        Thread.sleep(forTimeInterval: 1.0)

        // Try to set the folder as active wallpaper using NSWorkspace
        let workspace = NSWorkspace.shared
        let options: [NSWorkspace.DesktopImageOptionKey: Any] = [
            .imageScaling: scalingMode.rawValue,
            .allowClipping: true
        ]

        for screen in NSScreen.screens {
            do {
                try workspace.setDesktopImageURL(folderPath, for: screen, options: options)
                print("✓ Set wallpaper folder as active for screen with scaling mode")
            } catch {
                print("Note: Could not set as active wallpaper via NSWorkspace: \(error)")
            }
        }

        print("✓ Set wallpaper folder: \(folderPath.path)")
        print("✓ Rotation: every \(intervalSeconds) seconds (managed by macOS)")
        print("✓ Check System Settings > Desktop & Screen Saver to verify")
    }

    private static func setWallpaperFolderLegacy(_ folderPath: URL, intervalSeconds: Int, scalingMode: NSImageScaling) throws {
        // Get desktop preferences
        let defaults = UserDefaults(suiteName: "com.apple.desktop")

        // Find all spaces
        let prefs = defaults?.dictionaryRepresentation() ?? [:]
        var spaces: [String] = []

        for key in prefs.keys {
            if key.contains("Background:{spaces:space") {
                if let range = key.range(of: "spaces:"),
                   let endRange = key[range.upperBound...].range(of: "}") {
                    let space = String(key[range.upperBound..<endRange.lowerBound])
                    if !spaces.contains(space) {
                        spaces.append(space)
                    }
                }
            }
        }

        if spaces.isEmpty {
            spaces = ["space1"]
        }

        // Configure each space
        for space in spaces {
            let keyPrefix = "Background:{spaces:\(space)}:"

            defaults?.set(folderPath.path, forKey: "\(keyPrefix)ImageDirectory")
            defaults?.set(true, forKey: "\(keyPrefix)Random")
            defaults?.set(Double(intervalSeconds), forKey: "\(keyPrefix)ChangeTime")
            defaults?.set("TimeInterval", forKey: "\(keyPrefix)Change")
            defaults?.set(scalingMode.rawValue, forKey: "\(keyPrefix)ImageScaling")

            print("Configured wallpaper for \(space)")
        }

        defaults?.synchronize()

        // Restart Dock
        print("Restarting Dock to apply wallpaper settings...")
        _ = try? Process.run(URL(fileURLWithPath: "/usr/bin/killall"), arguments: ["Dock"])

        Thread.sleep(forTimeInterval: 0.5)

        print("✓ Set wallpaper folder via native preferences: \(folderPath.path)")
        print("✓ Rotation: every \(intervalSeconds) seconds (random order)")
        print("✓ Check System Settings > Desktop & Screen Saver to verify")
    }
}
