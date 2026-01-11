use std::path::PathBuf;
use std::process::Command;
use std::fs;
use crate::wallpaper_native;

fn get_random_image_from_folder(folder_path: &PathBuf) -> Result<PathBuf, String> {
    let entries = fs::read_dir(folder_path)
        .map_err(|e| format!("Failed to read directory: {}", e))?;

    let image_extensions = ["jpg", "jpeg", "png", "gif", "bmp", "tiff", "heic"];

    let images: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| {
            path.is_file() &&
            path.extension()
                .and_then(|ext| ext.to_str())
                .map(|ext| image_extensions.contains(&ext.to_lowercase().as_str()))
                .unwrap_or(false)
        })
        .collect();

    if images.is_empty() {
        return Err(format!(
            "No image files found in folder: {}",
            folder_path.display()
        ));
    }

    use std::time::{SystemTime, UNIX_EPOCH};
    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as usize;

    let index = seed % images.len();
    Ok(images[index].clone())
}

pub fn set_wallpaper_folder_with_rotation(folder_path: &PathBuf, interval_seconds: u64) -> Result<(), String> {
    // Try the native approach first - this properly sets rotation in preferences
    match wallpaper_native::set_wallpaper_folder_native(folder_path, interval_seconds) {
        Ok(_) => return Ok(()),
        Err(e) => {
            eprintln!("Native approach failed: {}, falling back to AppleScript", e);
        }
    }

    // Fallback to AppleScript approach
    set_wallpaper_folder_applescript(folder_path)
}

fn set_wallpaper_folder_applescript(folder_path: &PathBuf) -> Result<(), String> {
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

    // Try the folder-based approach first
    let folder_str = folder_path
        .to_str()
        .ok_or("Invalid path encoding")?;

    // First set the pictures folder
    let folder_script = format!(
        r#"tell application "System Events" to tell current desktop to set pictures folder to POSIX file "{}""#,
        folder_str
    );

    let output = Command::new("osascript")
        .arg("-e")
        .arg(&folder_script)
        .output()
        .map_err(|e| format!("Failed to execute osascript: {}", e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);

        // If folder-based approach fails, fall back to setting a single image
        if stderr.contains("-10000") || stderr.contains("AppleEvent handler failed") {
            eprintln!("Folder-based wallpaper setting failed, trying single image fallback...");

            let image_path = get_random_image_from_folder(folder_path)?;
            let image_str = image_path
                .to_str()
                .ok_or("Invalid image path encoding")?;

            let image_script = format!(
                r#"tell application "System Events" to tell every desktop to set picture to POSIX file "{}""#,
                image_str
            );

            let fallback_output = Command::new("osascript")
                .arg("-e")
                .arg(&image_script)
                .output()
                .map_err(|e| format!("Failed to execute fallback osascript: {}", e))?;

            if !fallback_output.status.success() {
                let fallback_stderr = String::from_utf8_lossy(&fallback_output.stderr);
                return Err(format!(
                    "AppleScript permission denied (both folder and single image failed).\n\
                    \n\
                    To fix this:\n\
                    1. Completely quit Terminal (Cmd+Q)\n\
                    2. Open System Settings > Privacy & Security\n\
                    3. Go to Automation > Enable 'System Events' for Terminal\n\
                    4. Go to Full Disk Access > Add and enable Terminal\n\
                    5. Restart Terminal and try again\n\
                    \n\
                    Original error: {}\n\
                    Fallback error: {}",
                    stderr,
                    fallback_stderr
                ));
            }

            println!("Set wallpaper to: {}", image_path.display());
            return Ok(());
        }

        return Err(format!("AppleScript error: {}", stderr));
    }

    // Now set an initial wallpaper from the folder to trigger the change
    let image_path = get_random_image_from_folder(folder_path)?;
    let image_str = image_path
        .to_str()
        .ok_or("Invalid image path encoding")?;

    let image_script = format!(
        r#"tell application "System Events" to tell current desktop to set picture to POSIX file "{}""#,
        image_str
    );

    let image_output = Command::new("osascript")
        .arg("-e")
        .arg(&image_script)
        .output()
        .map_err(|e| format!("Failed to set initial wallpaper: {}", e))?;

    if !image_output.status.success() {
        let stderr = String::from_utf8_lossy(&image_output.stderr);
        return Err(format!("Failed to set initial wallpaper: {}", stderr));
    }

    println!("Set wallpaper to: {}", image_path.display());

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
