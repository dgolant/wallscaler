use clap::Parser;
use core_graphics::display::{CGDisplay, CGMainDisplayID};
use std::path::PathBuf;
use std::process::Command;

#[derive(Parser, Debug)]
#[command(name = "wallscaler")]
#[command(about = "Daemon to set desktop wallpaper based on display aspect ratio", long_about = None)]
struct Args {
    #[arg(help = "Base path containing wallpaper subdirectories organized by aspect ratio")]
    wallpaper_path: PathBuf,
}

fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        let temp = b;
        b = a % b;
        a = temp;
    }
    a
}

fn get_aspect_ratio_string(width: u64, height: u64) -> String {
    let divisor = gcd(width, height);
    let w = width / divisor;
    let h = height / divisor;
    format!("{}:{}", w, h)
}

fn get_primary_display_aspect_ratio() -> Option<String> {
    unsafe {
        let main_display_id = CGMainDisplayID();
        let display = CGDisplay::new(main_display_id);

        let width = display.pixels_wide() as u64;
        let height = display.pixels_high() as u64;

        if width == 0 || height == 0 {
            return None;
        }

        Some(get_aspect_ratio_string(width, height))
    }
}

fn set_wallpaper_folder(folder_path: &PathBuf) -> Result<(), String> {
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
        return Err(format!("AppleScript error: {}", stderr));
    }

    Ok(())
}

fn update_wallpaper(base_path: &PathBuf) -> Result<(), String> {
    let aspect_ratio = get_primary_display_aspect_ratio()
        .ok_or("Failed to detect primary display")?;

    println!("Primary display aspect ratio: {}", aspect_ratio);

    let wallpaper_dir = base_path.join(&aspect_ratio);
    println!("Setting wallpaper directory: {}", wallpaper_dir.display());

    set_wallpaper_folder(&wallpaper_dir)?;

    println!("Wallpaper updated successfully");

    Ok(())
}

fn main() {
    let args = Args::parse();

    println!("Wallscaler daemon starting...");
    println!("Wallpaper base path: {}", args.wallpaper_path.display());

    if let Err(e) = update_wallpaper(&args.wallpaper_path) {
        eprintln!("Error updating wallpaper: {}", e);
        std::process::exit(1);
    }
}
