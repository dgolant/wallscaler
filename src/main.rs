use clap::Parser;
use cocoa::appkit::{NSApp, NSApplication, NSApplicationActivationPolicyAccessory};
use cocoa::base::{id, nil};
use cocoa::foundation::{NSAutoreleasePool, NSDefaultRunLoopMode, NSRunLoop, NSString};
use core_graphics::display::{CGDisplay, CGMainDisplayID};
use objc::declare::ClassDecl;
use objc::runtime::{Class, Object, Sel};
use objc::{class, msg_send, sel, sel_impl};
use std::path::PathBuf;
use std::process::Command;
use std::sync::Mutex;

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

static WALLPAPER_BASE_PATH: Mutex<Option<PathBuf>> = Mutex::new(None);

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

extern "C" fn screen_changed_callback(_this: &Object, _cmd: Sel, _notification: id) {
    println!("Display configuration changed, updating wallpaper...");

    if let Ok(guard) = WALLPAPER_BASE_PATH.lock() {
        if let Some(base_path) = guard.as_ref() {
            if let Err(e) = update_wallpaper(base_path) {
                eprintln!("Error updating wallpaper: {}", e);
            }
        }
    }
}

fn register_display_change_listener() -> Result<(), String> {
    unsafe {
        let superclass = class!(NSObject);
        let mut decl = ClassDecl::new("DisplayChangeObserver", superclass)
            .ok_or("Failed to create class declaration")?;

        decl.add_method(
            sel!(screenParametersChanged:),
            screen_changed_callback as extern "C" fn(&Object, Sel, id),
        );

        decl.register();

        Ok(())
    }
}

fn run_daemon(base_path: PathBuf) -> Result<(), String> {
    unsafe {
        let _pool = NSAutoreleasePool::new(nil);

        let app = NSApp();
        app.setActivationPolicy_(NSApplicationActivationPolicyAccessory);

        register_display_change_listener()?;

        let observer_class = Class::get("DisplayChangeObserver")
            .ok_or("Failed to get observer class")?;
        let observer: id = msg_send![observer_class, new];

        let notification_center: id = msg_send![
            class!(NSWorkspace),
            sharedWorkspace
        ];
        let notification_center: id = msg_send![notification_center, notificationCenter];

        let notification_name = NSString::alloc(nil)
            .init_str("NSApplicationDidChangeScreenParametersNotification");

        let _: () = msg_send![
            notification_center,
            addObserver: observer
            selector: sel!(screenParametersChanged:)
            name: notification_name
            object: nil
        ];

        println!("Listening for display configuration changes...");
        println!("Press Ctrl+C to stop");

        let run_loop = NSRunLoop::currentRunLoop();
        loop {
            let _: () = msg_send![
                run_loop,
                runMode: NSDefaultRunLoopMode
                beforeDate: msg_send![class!(NSDate), distantFuture]
            ];
        }
    }
}

fn main() {
    let args = Args::parse();

    println!("Wallscaler daemon starting...");
    println!("Wallpaper base path: {}", args.wallpaper_path.display());

    if let Err(e) = update_wallpaper(&args.wallpaper_path) {
        eprintln!("Error updating wallpaper: {}", e);
        std::process::exit(1);
    }

    {
        let mut path_guard = WALLPAPER_BASE_PATH.lock().unwrap();
        *path_guard = Some(args.wallpaper_path.clone());
    }

    if let Err(e) = run_daemon(args.wallpaper_path) {
        eprintln!("Daemon error: {}", e);
        std::process::exit(1);
    }
}
