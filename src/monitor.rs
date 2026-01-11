use crate::display::get_primary_display_aspect_ratio;
use crate::wallpaper::set_wallpaper_folder;
use cocoa::appkit::{NSApp, NSApplication, NSApplicationActivationPolicyAccessory};
use cocoa::base::{id, nil};
use cocoa::foundation::{NSAutoreleasePool, NSDefaultRunLoopMode, NSRunLoop, NSString};
use objc::declare::ClassDecl;
use objc::runtime::{Class, Object, Sel};
use objc::{class, msg_send, sel, sel_impl};
use std::path::PathBuf;
use std::sync::Mutex;

static WALLPAPER_BASE_PATH: Mutex<Option<PathBuf>> = Mutex::new(None);
static USE_STANDARD_RATIOS: Mutex<bool> = Mutex::new(false);
static ROTATION_INTERVAL: Mutex<u64> = Mutex::new(900); // 15 minutes default
static ROTATION_ENABLED: Mutex<bool> = Mutex::new(true);

pub fn update_wallpaper(base_path: &PathBuf) -> Result<(), String> {
    let use_standard = *USE_STANDARD_RATIOS.lock().unwrap();
    let aspect_ratio = get_primary_display_aspect_ratio(use_standard)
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

pub fn run_daemon(_base_path: PathBuf) -> Result<(), String> {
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

        let rotation_enabled = *ROTATION_ENABLED.lock().unwrap();
        let interval = *ROTATION_INTERVAL.lock().unwrap();

        if rotation_enabled {
            println!("Wallpaper rotation active (every {} seconds)", interval);
        }
        println!("Press Ctrl+C to stop");

        let run_loop: id = NSRunLoop::currentRunLoop();
        loop {
            let wake_date: id = if rotation_enabled {
                // Wake up after interval seconds to rotate wallpaper
                msg_send![class!(NSDate), dateWithTimeIntervalSinceNow: interval as f64]
            } else {
                // No rotation, wait forever
                msg_send![class!(NSDate), distantFuture]
            };

            let _: () = msg_send![
                run_loop,
                runMode: NSDefaultRunLoopMode
                beforeDate: wake_date
            ];

            // When we wake up, rotate wallpaper if enabled
            if rotation_enabled {
                if let Ok(guard) = WALLPAPER_BASE_PATH.lock() {
                    if let Some(base_path) = guard.as_ref() {
                        if let Err(e) = update_wallpaper(base_path) {
                            eprintln!("Error rotating wallpaper: {}", e);
                        }
                    }
                }
            }
        }
    }
}

pub fn set_base_path(path: PathBuf) {
    let mut path_guard = WALLPAPER_BASE_PATH.lock().unwrap();
    *path_guard = Some(path);
}

pub fn set_use_standard_ratios(use_standard: bool) {
    let mut flag_guard = USE_STANDARD_RATIOS.lock().unwrap();
    *flag_guard = use_standard;
}

pub fn set_rotation_config(interval_seconds: u64, disabled: bool) {
    let mut interval_guard = ROTATION_INTERVAL.lock().unwrap();
    *interval_guard = interval_seconds;

    let mut enabled_guard = ROTATION_ENABLED.lock().unwrap();
    *enabled_guard = !disabled;
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_update_wallpaper_with_nonexistent_aspect_ratio_folder() {
        let temp_base = std::env::temp_dir().join("wallscaler_test_base");
        fs::create_dir_all(&temp_base).unwrap();

        // This will try to set wallpaper to a non-existent aspect ratio subfolder
        // and should fail with appropriate error
        let result = update_wallpaper(&temp_base);

        // Either display detection fails or wallpaper folder doesn't exist
        assert!(result.is_err());

        fs::remove_dir_all(&temp_base).ok();
    }

    #[test]
    fn test_set_base_path() {
        let test_path = PathBuf::from("/test/path");
        set_base_path(test_path.clone());

        let guard = WALLPAPER_BASE_PATH.lock().unwrap();
        assert_eq!(guard.as_ref().unwrap(), &test_path);
    }
}
