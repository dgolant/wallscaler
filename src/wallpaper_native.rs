use std::path::PathBuf;
use std::process::Command;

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
