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

    // Get the current space identifier
    let output = Command::new("defaults")
        .arg("read")
        .arg("com.apple.desktop")
        .output()
        .map_err(|e| format!("Failed to read desktop preferences: {}", e))?;

    // Write the folder path
    let status = Command::new("defaults")
        .arg("write")
        .arg("com.apple.desktop")
        .arg("Background:{spaces:space1}:ImageDirectory")
        .arg("-string")
        .arg(path_str)
        .status()
        .map_err(|e| format!("Failed to set image directory: {}", e))?;

    if !status.success() {
        return Err("Failed to set image directory".to_string());
    }

    // Set random order
    let status = Command::new("defaults")
        .arg("write")
        .arg("com.apple.desktop")
        .arg("Background:{spaces:space1}:Random")
        .arg("-bool")
        .arg("true")
        .status()
        .map_err(|e| format!("Failed to set random order: {}", e))?;

    if !status.success() {
        return Err("Failed to set random order".to_string());
    }

    // Set change interval
    let status = Command::new("defaults")
        .arg("write")
        .arg("com.apple.desktop")
        .arg("Background:{spaces:space1}:ChangeTime")
        .arg("-float")
        .arg(format!("{}", interval_seconds))
        .status()
        .map_err(|e| format!("Failed to set change interval: {}", e))?;

    if !status.success() {
        return Err("Failed to set change interval".to_string());
    }

    // Set to use time interval
    let status = Command::new("defaults")
        .arg("write")
        .arg("com.apple.desktop")
        .arg("Background:{spaces:space1}:Change")
        .arg("-string")
        .arg("TimeInterval")
        .status()
        .map_err(|e| format!("Failed to set change mode: {}", e))?;

    if !status.success() {
        return Err("Failed to set change mode".to_string());
    }

    // Kill and restart Dock to apply changes
    let _status = Command::new("killall")
        .arg("Dock")
        .status();

    println!("Set wallpaper folder via native preferences: {}", folder_path.display());
    println!("Rotation: every {} seconds (random order)", interval_seconds);

    Ok(())
}
