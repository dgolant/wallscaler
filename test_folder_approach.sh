#!/bin/bash
# Test the exact AppleScript command that's failing

FOLDER="$1"

if [ -z "$FOLDER" ]; then
    echo "Usage: $0 /path/to/wallpaper/folder"
    exit 1
fi

echo "Testing folder-based wallpaper setting..."
echo "Folder: $FOLDER"
echo ""

# Test 1: Can we access the desktop?
echo "Test 1: Accessing desktop..."
osascript -e 'tell application "System Events" to get properties of current desktop' 2>&1
echo ""

# Test 2: Can we read current picture?
echo "Test 2: Reading current wallpaper..."
osascript -e 'tell application "System Events" to tell current desktop to get picture' 2>&1
echo ""

# Test 3: Can we read picture rotation setting?
echo "Test 3: Reading picture rotation setting..."
osascript -e 'tell application "System Events" to tell current desktop to get picture rotation' 2>&1
echo ""

# Test 4: Can we read pictures folder?
echo "Test 4: Reading pictures folder..."
osascript -e 'tell application "System Events" to tell current desktop to get pictures folder' 2>&1
echo ""

# Test 5: Try to SET pictures folder (the failing command)
echo "Test 5: Setting pictures folder (THIS IS THE FAILING COMMAND)..."
osascript -e "tell application \"System Events\" to tell every desktop to set pictures folder to POSIX file \"$FOLDER\"" 2>&1
echo ""

# Test 6: Try simpler version - just one desktop
echo "Test 6: Setting pictures folder for current desktop only..."
osascript -e "tell application \"System Events\" to tell current desktop to set pictures folder to POSIX file \"$FOLDER\"" 2>&1
echo ""

# Test 7: Try with explicit error handling
echo "Test 7: Detailed error from full command..."
osascript <<EOF 2>&1
tell application "System Events"
    tell every desktop
        set picture rotation to 1
        set pictures folder to POSIX file "$FOLDER"
        set random order to true
        set change interval to 1800
    end tell
end tell
EOF
