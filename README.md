# Wallscaler

A macOS daemon that automatically switches desktop wallpaper directories based on the aspect ratio of your primary display.

## Overview

Wallscaler monitors your display configuration and automatically updates your desktop wallpaper source directory to match the aspect ratio of your primary display. This is useful when:

- You have a laptop with built-in display and external monitors with different aspect ratios
- You want different wallpapers optimized for different screen dimensions
- You frequently connect/disconnect external displays

## How It Works

1. Detects the primary display's resolution
2. Calculates the simplified aspect ratio (e.g., 16x9, 16x10, 21x9)
3. Sets the wallpaper directory to `<base_path>/<aspect_ratio>/`
4. Listens for display configuration changes
5. Automatically updates wallpaper when displays are connected/disconnected

## Prerequisites

- macOS
- Rust toolchain (to build from source)

## Building

```bash
cargo build --release
```

The binary will be at `target/release/wallscaler`

## Usage

### Basic Usage

```bash
./target/release/wallscaler /path/to/wallpapers
```

Replace `/path/to/wallpapers` with the base directory containing your wallpaper subdirectories.

### Standard Aspect Ratios

By default, wallscaler uses the exact simplified aspect ratio (e.g., 1366x768 becomes 683x384). To round to the nearest standard aspect ratio instead, use the `--standard` flag:

```bash
./target/release/wallscaler --standard /path/to/wallpapers
# or use the short form
./target/release/wallscaler -s /path/to/wallpapers
```

Standard aspect ratios supported:
- **4x3** - Classic monitors (1024x768, 1600x1200)
- **16x10** - MacBook Pro, some laptops (1280x800, 1680x1050, 2560x1600)
- **16x9** - Most modern displays (1920x1080, 2560x1440, 3840x2160)
- **21x9** - Ultrawide monitors (2560x1080, 3440x1440)
- **32x9** - Super ultrawide monitors (5120x1440)

This is useful when you have displays with unusual exact ratios but want to use common wallpaper sets.

### Directory Structure

Organize your wallpapers in subdirectories named by aspect ratio:

```
/path/to/wallpapers/
├── 16x9/
│   ├── wallpaper1.jpg
│   ├── wallpaper2.jpg
│   └── ...
├── 16x10/
│   ├── wallpaper1.jpg
│   └── ...
└── 21x9/
    ├── wallpaper1.jpg
    └── ...
```

### Example

If you have wallpapers in `~/Pictures/Wallpapers`:

```bash
./target/release/wallscaler ~/Pictures/Wallpapers
```

When your MacBook Pro (16x10) is open, wallpapers from `~/Pictures/Wallpapers/16x10/` will be used.
When connected to an external monitor (16x9), wallpapers automatically switch to `~/Pictures/Wallpapers/16x9/`.

## Running as a Background Service

To run wallscaler automatically at login, create a launchd plist:

1. Create `~/Library/LaunchAgents/com.wallscaler.plist`:

```xml
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>com.wallscaler</string>
    <key>ProgramArguments</key>
    <array>
        <string>/path/to/wallscaler</string>
        <string>--standard</string>
        <string>/path/to/your/wallpapers</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>KeepAlive</key>
    <true/>
    <key>StandardOutPath</key>
    <string>/tmp/wallscaler.log</string>
    <key>StandardErrorPath</key>
    <string>/tmp/wallscaler.err</string>
</dict>
</plist>
```

**Note:** The `--standard` flag is optional. Remove it from the `ProgramArguments` array if you want to use exact aspect ratios.

2. Load the service:

```bash
launchctl load ~/Library/LaunchAgents/com.wallscaler.plist
```

3. To stop the service:

```bash
launchctl unload ~/Library/LaunchAgents/com.wallscaler.plist
```

## Wallpaper Settings

Wallscaler configures your wallpapers with:
- Picture rotation enabled
- Random order
- Change interval: 30 minutes (1800 seconds)

You can modify these settings in the `set_wallpaper_folder()` function in `src/main.rs`.

## Troubleshooting

### "Wallpaper folder does not exist" error

Ensure the subdirectory for your display's aspect ratio exists. For example, if your display is 2560x1600 (16x10), you need a `16x10/` subdirectory.

To check your display's aspect ratio, run the daemon once and check the output:
```
Primary display aspect ratio: 16x10
```

### Wallpaper not updating

- Check that System Preferences > Security & Privacy allows the terminal or application running wallscaler to control your computer
- Verify the wallpaper directories contain image files
- Check logs if running as a service: `/tmp/wallscaler.log` and `/tmp/wallscaler.err`

## License

MIT
