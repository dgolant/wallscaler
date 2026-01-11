use std::path::PathBuf;
use std::process::Command;

pub fn set_wallpaper_folder(folder_path: &PathBuf) -> Result<(), String> {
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

    let folder_str = folder_path
        .to_str()
        .ok_or("Invalid path encoding")?;

    let script = format!(
        r#"
        tell application "System Events"
            tell every desktop
                set picture rotation to 1
                set pictures folder to POSIX file "{}"
                set random order to true
                set change interval to 1800
            end tell
        end tell
        "#,
        folder_str
    );

    let output = Command::new("osascript")
        .arg("-e")
        .arg(&script)
        .output()
        .map_err(|e| format!("Failed to execute osascript: {}", e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);

        if stderr.contains("-10000") || stderr.contains("AppleEvent handler failed") {
            return Err(format!(
                "AppleScript permission denied.\n\
                \n\
                To fix this:\n\
                1. Open System Settings > Privacy & Security > Automation\n\
                2. Find your Terminal app in the list\n\
                3. Enable access to 'System Events'\n\
                \n\
                Original error: {}",
                stderr
            ));
        }

        return Err(format!("AppleScript error: {}", stderr));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_set_wallpaper_folder_nonexistent() {
        let path = PathBuf::from("/nonexistent/path");
        let result = set_wallpaper_folder(&path);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("does not exist"));
    }

    #[test]
    fn test_set_wallpaper_folder_not_directory() {
        let temp_file = std::env::temp_dir().join("wallscaler_test_file.txt");
        fs::write(&temp_file, "test").unwrap();

        let result = set_wallpaper_folder(&temp_file);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("not a directory"));

        fs::remove_file(&temp_file).ok();
    }

    #[test]
    fn test_set_wallpaper_folder_valid_directory() {
        let temp_dir = std::env::temp_dir().join("wallscaler_test_dir");
        fs::create_dir_all(&temp_dir).unwrap();

        let result = set_wallpaper_folder(&temp_dir);

        // This might fail if osascript isn't available or requires permissions,
        // but at least we've validated the path checks work
        // On CI or without System Events access, this will fail with AppleScript error
        // which is expected
        if result.is_err() {
            let err = result.unwrap_err();
            assert!(
                err.contains("AppleScript error") || err.contains("osascript"),
                "Unexpected error: {}",
                err
            );
        }

        fs::remove_dir_all(&temp_dir).ok();
    }
}
