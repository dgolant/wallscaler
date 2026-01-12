use std::path::PathBuf;
use std::process::Command;
use cocoa::base::{id, nil, YES};
use cocoa::foundation::NSString;
use objc::{class, msg_send, sel, sel_impl};

fn set_wallpaper_folder_macos26(folder_path: &PathBuf, interval_seconds: u64) -> Result<(), String> {
    unsafe {
        let path_str = folder_path
            .to_str()
            .ok_or("Invalid path encoding")?;

        // Create NSURL for the folder
        let ns_path = NSString::alloc(nil).init_str(path_str);
        let folder_url: id = msg_send![class!(NSURL), fileURLWithPath: ns_path];

        // Create bookmark data for sandbox access (required on macOS 26)
        let mut error: id = nil;
        let bookmark_data: id = msg_send![
            folder_url,
            bookmarkDataWithOptions: 0x200  // NSURLBookmarkCreationMinimalBookmark
            includingResourceValuesForKeys: nil
            relativeToURL: nil
            error: &mut error
        ];

        if bookmark_data == nil {
            let error_msg = if error != nil {
                let desc: id = msg_send![error, localizedDescription];
                let c_str: *const i8 = msg_send![desc, UTF8String];
                if !c_str.is_null() {
                    let err_str = std::ffi::CStr::from_ptr(c_str).to_string_lossy().into_owned();
                    format!("Failed to create bookmark data: {}", err_str)
                } else {
                    "Failed to create bookmark data (unknown error)".to_string()
                }
            } else {
                "Failed to create bookmark data (no error info)".to_string()
            };
            return Err(error_msg);
        }

        // Generate UUID for the folder entry
        let uuid: id = msg_send![class!(NSUUID), UUID];
        let uuid_string: id = msg_send![uuid, UUIDString];

        // Get current date
        let date: id = msg_send![class!(NSDate), date];

        // Create the folder entry dictionary
        let entry: id = msg_send![class!(NSMutableDictionary), dictionary];
        let id_key = NSString::alloc(nil).init_str("id");
        let date_key = NSString::alloc(nil).init_str("dateAdded");
        let url_key = NSString::alloc(nil).init_str("originalURL");
        let bookmark_key = NSString::alloc(nil).init_str("originalURLBookmarkData");

        // Convert NSURL to string for plist serialization
        let url_string: id = msg_send![folder_url, absoluteString];

        let _: () = msg_send![entry, setObject: uuid_string forKey: id_key];
        let _: () = msg_send![entry, setObject: date forKey: date_key];
        let _: () = msg_send![entry, setObject: url_string forKey: url_key];
        let _: () = msg_send![entry, setObject: bookmark_data forKey: bookmark_key];

        // Read existing preferences or create new
        let home = std::env::var("HOME").map_err(|_| "Failed to get HOME")?;
        let plist_path = format!(
            "{}/Library/Containers/com.apple.wallpaper.extension.image/Data/Library/Preferences/com.apple.wallpaper.extension.image.plist",
            home
        );

        // Ensure the parent directory exists
        let plist_dir = format!(
            "{}/Library/Containers/com.apple.wallpaper.extension.image/Data/Library/Preferences",
            home
        );
        std::fs::create_dir_all(&plist_dir).map_err(|e| format!("Failed to create preferences directory: {}", e))?;

        let plist_path_ns = NSString::alloc(nil).init_str(&plist_path);
        let plist_url: id = msg_send![class!(NSURL), fileURLWithPath: plist_path_ns];

        // Try to read existing plist
        let existing_data: id = msg_send![class!(NSData), dataWithContentsOfURL: plist_url];
        let prefs: id = if existing_data != nil {
            let mut read_error: id = nil;
            let plist: id = msg_send![
                class!(NSPropertyListSerialization),
                propertyListWithData: existing_data
                options: 1  // NSPropertyListMutableContainersAndLeaves
                format: 0 as *mut usize
                error: &mut read_error
            ];
            if plist == nil {
                eprintln!("Warning: Failed to read existing plist, creating new one");
                msg_send![class!(NSMutableDictionary), dictionary]
            } else {
                plist
            }
        } else {
            msg_send![class!(NSMutableDictionary), dictionary]
        };

        // Get or create the folders array
        let folders_key = NSString::alloc(nil).init_str("folders");
        let folders: id = msg_send![prefs, objectForKey: folders_key];
        let folders_array: id = if folders == nil {
            msg_send![class!(NSMutableArray), array]
        } else {
            msg_send![folders, mutableCopy]
        };

        // Add our folder entry
        let _: () = msg_send![folders_array, addObject: entry];

        // Update the prefs
        let _: () = msg_send![prefs, setObject: folders_array forKey: folders_key];

        // Write back to plist
        let mut error: id = nil;
        let data: id = msg_send![
            class!(NSPropertyListSerialization),
            dataWithPropertyList: prefs
            format: 200  // NSPropertyListBinaryFormat_v1_0
            options: 0
            error: &mut error
        ];

        if data == nil {
            let error_msg = if error != nil {
                let desc: id = msg_send![error, localizedDescription];
                let c_str: *const i8 = msg_send![desc, UTF8String];
                if !c_str.is_null() {
                    let err_str = std::ffi::CStr::from_ptr(c_str).to_string_lossy().into_owned();
                    format!("Failed to serialize preferences: {}", err_str)
                } else {
                    "Failed to serialize preferences (unknown error)".to_string()
                }
            } else {
                "Failed to serialize preferences (no error info)".to_string()
            };
            return Err(error_msg);
        }

        let success: bool = msg_send![data, writeToURL: plist_url atomically: YES];
        if !success {
            return Err("Failed to write preferences file".to_string());
        }

        println!("✓ Added folder to macOS 26 wallpaper preferences");
    }

    // Restart the services
    println!("Restarting wallpaper services...");
    let _ = Command::new("killall").arg("cfprefsd").status();
    let _ = Command::new("killall").arg("WallpaperAgent").status();

    std::thread::sleep(std::time::Duration::from_millis(1000));

    println!("✓ Set wallpaper folder: {}", folder_path.display());
    println!("✓ Rotation: every {} seconds (managed by macOS)", interval_seconds);
    println!("✓ Check System Settings > Desktop & Screen Saver to verify");

    Ok(())
}

pub fn set_wallpaper_folder_native(folder_path: &PathBuf, interval_seconds: u64) -> Result<(), String> {
    if !folder_path.exists() {
        return Err(format!(
            "Wallpaper folder does not exist: {}",
            folder_path.display()
        ));
    }

    if !folder_path.is_dir() {
        return Err(format!(
            "Path is not a directory: {}",
            folder_path.display()
        ));
    }

    // Detect macOS version
    let output = Command::new("sw_vers")
        .arg("-productVersion")
        .output()
        .map_err(|e| format!("Failed to get macOS version: {}", e))?;

    let version_str = String::from_utf8_lossy(&output.stdout);
    let major_version = version_str.split('.').next().unwrap_or("0").trim().parse::<u32>().unwrap_or(0);

    // macOS 26+ uses the new wallpaper extension system
    if major_version >= 26 {
        println!("Detected macOS 26+, using new wallpaper API");
        return set_wallpaper_folder_macos26(folder_path, interval_seconds);
    }

    // Fall through to old method for macOS 15 and earlier
    println!("Detected macOS {}, using legacy wallpaper API", major_version);

    let path_str = folder_path
        .to_str()
        .ok_or("Invalid path encoding")?;

    // Use defaults write to set the desktop picture preferences
    // This is the most reliable way to configure folder rotation

    // Get existing space keys
    let output = Command::new("defaults")
        .arg("read")
        .arg("com.apple.desktop")
        .output()
        .map_err(|e| format!("Failed to read desktop preferences: {}", e))?;

    let prefs_str = String::from_utf8_lossy(&output.stdout);

    // Find all space identifiers (space1, space2, etc.)
    let mut spaces = Vec::new();
    for line in prefs_str.lines() {
        if line.contains("Background:{spaces:space") {
            // Extract just the "spaceN" part - find "spaces:" and take everything after it until "}"
            if let Some(spaces_start) = line.find("spaces:") {
                let after_spaces = &line[spaces_start+7..]; // skip "spaces:"
                if let Some(end) = after_spaces.find("}") {
                    let space = &after_spaces[..end];
                    if !spaces.contains(&space.to_string()) {
                        spaces.push(space.to_string());
                    }
                }
            }
        }
    }

    // If no spaces found, default to space1
    if spaces.is_empty() {
        spaces.push("space1".to_string());
    }

    // Apply settings to all spaces
    for space in &spaces {
        let key_prefix = format!("Background:{{spaces:{}}}:", space);

        // Write the folder path
        let status = Command::new("defaults")
            .arg("write")
            .arg("com.apple.desktop")
            .arg(format!("{}ImageDirectory", key_prefix))
            .arg("-string")
            .arg(path_str)
            .status()
            .map_err(|e| format!("Failed to set image directory: {}", e))?;

        if !status.success() {
            return Err(format!("Failed to set image directory for {}", space));
        }

        // Set random order
        let status = Command::new("defaults")
            .arg("write")
            .arg("com.apple.desktop")
            .arg(format!("{}Random", key_prefix))
            .arg("-bool")
            .arg("true")
            .status()
            .map_err(|e| format!("Failed to set random order: {}", e))?;

        if !status.success() {
            return Err(format!("Failed to set random order for {}", space));
        }

        // Set change interval
        let status = Command::new("defaults")
            .arg("write")
            .arg("com.apple.desktop")
            .arg(format!("{}ChangeTime", key_prefix))
            .arg("-float")
            .arg(format!("{}", interval_seconds))
            .status()
            .map_err(|e| format!("Failed to set change interval: {}", e))?;

        if !status.success() {
            return Err(format!("Failed to set change interval for {}", space));
        }

        // Set to use time interval
        let status = Command::new("defaults")
            .arg("write")
            .arg("com.apple.desktop")
            .arg(format!("{}Change", key_prefix))
            .arg("-string")
            .arg("TimeInterval")
            .status()
            .map_err(|e| format!("Failed to set change mode: {}", e))?;

        if !status.success() {
            return Err(format!("Failed to set change mode for {}", space));
        }

        println!("Configured wallpaper for {}", space);
    }

    // Kill and restart Dock to apply changes
    println!("Restarting Dock to apply wallpaper settings...");
    let status = Command::new("killall")
        .arg("Dock")
        .status();

    if status.is_err() || !status.unwrap().success() {
        eprintln!("Warning: Failed to restart Dock. Changes may not be visible until logout/login.");
    }

    // Give Dock a moment to restart
    std::thread::sleep(std::time::Duration::from_millis(500));

    println!("✓ Set wallpaper folder via native preferences: {}", folder_path.display());
    println!("✓ Rotation: every {} seconds (random order)", interval_seconds);
    println!("✓ Check System Settings > Desktop & Screen Saver to verify");

    Ok(())
}
