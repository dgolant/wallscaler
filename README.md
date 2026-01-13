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
3. Adds the wallpaper directory to macOS System Settings as a folder source
4. Automatically sets it as the active wallpaper
5. Monitors for display configuration changes using multiple detection mechanisms:
   - NSApplication screen parameter notifications
   - Core Graphics display reconfiguration callbacks
6. Automatically updates wallpaper when:
   - External displays are connected or disconnected
   - Display resolution is changed
   - The aspect ratio of the active display changes

## Prerequisites

- macOS 13 (Ventura) or later
- Swift 5.9 or later (to build from source)

## Building

```bash
swift build --configuration release
```

The binary will be at `.build/release/wallscaler`

## Usage

### Basic Usage

```bash
.build/release/wallscaler /path/to/wallpapers
```

Replace `/path/to/wallpapers` with the base directory containing your wallpaper subdirectories.

### Options

```bash
wallscaler [OPTIONS] <WALLPAPER_PATH>

Arguments:
  <WALLPAPER_PATH>  Base path containing wallpaper subdirectories organized by aspect ratio

Options:
  -s, --standard           Round aspect ratios to nearest standard (16x9, 16x10, 4x3, 21x9, 32x9)
  -i, --interval <SECONDS> Wallpaper rotation interval in seconds (default: 900)
  -r, --no-rotate          Disable automatic wallpaper rotation
  -m, --scaling <MODE>     Wallpaper scaling mode: fill, fit, stretch, center, tile (default: center)
  -h, --help               Print help
```

### Standard Aspect Ratios

By default, wallscaler uses the exact simplified aspect ratio (e.g., 1366x768 becomes 683x384). To round to the nearest standard aspect ratio instead, use the `--standard` flag:

```bash
.build/release/wallscaler --standard /path/to/wallpapers
# or use the short form
.build/release/wallscaler -s /path/to/wallpapers
```

Standard aspect ratios supported:
- **4x3** - Classic monitors (1024x768, 1600x1200)
- **16x10** - MacBook Pro, some laptops (1280x800, 1680x1050, 2560x1600)
- **16x9** - Most modern displays (1920x1080, 2560x1440, 3840x2160)
- **21x9** - Ultrawide monitors (2560x1080, 3440x1440)
- **32x9** - Super ultrawide monitors (5120x1440)

This is useful when you have displays with unusual exact ratios but want to use common wallpaper sets.

### Rotation Interval

Specify how often wallpapers should rotate:

```bash
.build/release/wallscaler -i 60 ~/Pictures/Wallpapers  # Rotate every 60 seconds
.build/release/wallscaler -i 300 ~/Pictures/Wallpapers # Rotate every 5 minutes
```

**Note:** The interval parameter is currently advisory only. On macOS 26 (Sequoia), the rotation interval must be set manually in System Settings after the folder is added. The daemon will automatically add the folder and set it as active, but you'll need to configure your preferred rotation interval through the System Settings UI. This is a limitation of the macOS wallpaper API - the interval setting is not accessible programmatically.

### Scaling Mode

Control how wallpapers are displayed on your screen:

```bash
.build/release/wallscaler -m center ~/Pictures/Wallpapers  # Center image without scaling (default)
.build/release/wallscaler -m fill ~/Pictures/Wallpapers    # Scale to fill screen, may crop
.build/release/wallscaler -m fit ~/Pictures/Wallpapers     # Scale to fit, letterboxing if needed
.build/release/wallscaler -m stretch ~/Pictures/Wallpapers # Stretch to fill, may distort
```

Available modes:
- **center** (default) - Display image at original size, centered
- **fill** - Scale proportionally to fill the screen, cropping if necessary
- **fit** - Scale proportionally to fit within the screen, adding letterboxing if necessary
- **stretch** - Scale non-proportionally to fill the screen exactly (may distort aspect ratio)
- **tile** - Tile the image (note: limited support, falls back to center)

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
.build/release/wallscaler -s -m center ~/Pictures/Wallpapers
```

When your MacBook Pro (16x10) is open, wallpapers from `~/Pictures/Wallpapers/16x10/` will be used and centered on screen.
When connected to an external monitor (16x9 or 21x9), wallpapers automatically switch to the appropriate directory.

## macOS Version Compatibility

Wallscaler automatically detects your macOS version and uses the appropriate API:

- **macOS 26+ (Sequoia)**: Uses the modern wallpaper extension system with full sandbox support
- **macOS 15 and earlier**: Uses legacy desktop preferences system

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
        <string>/path/to/.build/release/wallscaler</string>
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

## Troubleshooting

### "Wallpaper folder does not exist" error

Ensure the subdirectory for your display's aspect ratio exists. For example, if your display is 2560x1600 (16x10), you need a `16x10/` subdirectory.

To check your display's aspect ratio, run the daemon once and check the output:
```
Primary display aspect ratio: 16x10
```

### Wallpaper folder appears but isn't active

The first time you run wallscaler, it will add the folder to System Settings and automatically set it as active. If it's not active:

1. Open System Settings > Desktop & Screen Saver (or Wallpaper)
2. Click on the folder to select it
3. Set your preferred rotation interval

### Rotation interval not being set

On macOS 26+, the rotation interval cannot be set programmatically due to API limitations. After wallscaler adds the folder, you need to manually set the interval in System Settings. This only needs to be done once per folder - the setting will persist.

### Wallpaper not updating when displays change

- Check that System Settings > Privacy & Security allows Terminal or your application to control your computer
- Verify the wallpaper directories contain image files
- Check logs if running as a service: `/tmp/wallscaler.log` and `/tmp/wallscaler.err`

## Known Limitations

- **Rotation Interval (macOS 26+)**: The wallpaper rotation interval cannot be set programmatically on macOS 26 (Sequoia) and must be configured manually in System Settings after the folder is added. This is due to limitations in the macOS wallpaper extension API.

- **Gray Screen During Folder Switch (macOS 26+)**: When switching between wallpaper folders (e.g., when connecting/disconnecting external displays or changing resolution), the wallpaper may briefly show as gray for 1-5 seconds. This occurs while WallpaperAgent restarts and loads the new folder. The duration is inconsistent and appears to be related to how quickly macOS services restart and process the new folder configuration. This is a known issue with the current implementation - contributions welcome if you have ideas for a smoother transition.

## License

MIT
