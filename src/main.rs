mod display;
mod monitor;
mod wallpaper;
mod wallpaper_native;

use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "wallscaler")]
#[command(about = "Daemon to set desktop wallpaper based on display aspect ratio", long_about = None)]
struct Args {
    #[arg(help = "Base path containing wallpaper subdirectories organized by aspect ratio")]
    wallpaper_path: PathBuf,

    #[arg(
        short = 's',
        long = "standard",
        help = "Round aspect ratios to nearest standard (16x9, 16x10, 4x3, 21x9, 32x9)"
    )]
    use_standard: bool,

    #[arg(
        short = 'i',
        long = "interval",
        default_value = "900",
        help = "Wallpaper rotation interval in seconds (default: 900 = 15 minutes)"
    )]
    rotation_interval: u64,

    #[arg(
        short = 'r',
        long = "no-rotate",
        help = "Disable automatic wallpaper rotation"
    )]
    no_rotate: bool,
}

fn main() {
    let args = Args::parse();

    println!("Wallscaler daemon starting...");
    println!("Wallpaper base path: {}", args.wallpaper_path.display());
    if args.use_standard {
        println!("Using standard aspect ratios (16x9, 16x10, 4x3, 21x9, 32x9)");
    }
    if !args.no_rotate {
        println!(
            "Wallpaper rotation enabled: changing every {} seconds ({} minutes)",
            args.rotation_interval,
            args.rotation_interval / 60
        );
    }

    monitor::set_use_standard_ratios(args.use_standard);
    monitor::set_base_path(args.wallpaper_path.clone());
    monitor::set_rotation_config(args.rotation_interval, args.no_rotate);

    if let Err(e) = monitor::update_wallpaper(&args.wallpaper_path) {
        eprintln!("Error updating wallpaper: {}", e);
        std::process::exit(1);
    }

    if let Err(e) = monitor::run_daemon(args.wallpaper_path) {
        eprintln!("Daemon error: {}", e);
        std::process::exit(1);
    }
}
