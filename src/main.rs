use clap::Parser;
use core_graphics::display::{CGDisplay, CGMainDisplayID};
use std::path::PathBuf;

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

fn main() {
    let args = Args::parse();

    println!("Wallscaler daemon starting...");
    println!("Wallpaper base path: {}", args.wallpaper_path.display());

    if let Some(aspect_ratio) = get_primary_display_aspect_ratio() {
        println!("Primary display aspect ratio: {}", aspect_ratio);
        let wallpaper_dir = args.wallpaper_path.join(&aspect_ratio);
        println!("Target wallpaper directory: {}", wallpaper_dir.display());
    } else {
        eprintln!("Failed to detect primary display");
    }
}
