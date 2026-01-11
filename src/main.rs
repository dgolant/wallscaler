mod display;
mod monitor;
mod wallpaper;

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
}

fn main() {
    let args = Args::parse();

    println!("Wallscaler daemon starting...");
    println!("Wallpaper base path: {}", args.wallpaper_path.display());
    if args.use_standard {
        println!("Using standard aspect ratios (16x9, 16x10, 4x3, 21x9, 32x9)");
    }

    monitor::set_use_standard_ratios(args.use_standard);

    if let Err(e) = monitor::update_wallpaper(&args.wallpaper_path) {
        eprintln!("Error updating wallpaper: {}", e);
        std::process::exit(1);
    }

    monitor::set_base_path(args.wallpaper_path.clone());

    if let Err(e) = monitor::run_daemon(args.wallpaper_path) {
        eprintln!("Daemon error: {}", e);
        std::process::exit(1);
    }
}
