#!/bin/bash
# Diagnostic script to test macOS wallpaper permissions

echo "=== Testing AppleScript Permissions ==="
echo ""

echo "Test 1: Basic System Events access..."
osascript -e 'tell application "System Events" to get name' 2>&1
if [ $? -eq 0 ]; then
    echo "✓ System Events accessible"
else
    echo "✗ System Events NOT accessible"
fi
echo ""

echo "Test 2: Desktop access..."
osascript -e 'tell application "System Events" to get name of every desktop' 2>&1
if [ $? -eq 0 ]; then
    echo "✓ Desktop accessible"
else
    echo "✗ Desktop NOT accessible"
fi
echo ""

echo "Test 3: Try to read current wallpaper..."
osascript -e 'tell application "System Events" to tell current desktop to get picture' 2>&1
if [ $? -eq 0 ]; then
    echo "✓ Can read wallpaper"
else
    echo "✗ Cannot read wallpaper"
fi
echo ""

echo "Test 4: Try simpler approach (Finder)..."
osascript -e 'tell application "Finder" to get desktop picture' 2>&1
if [ $? -eq 0 ]; then
    echo "✓ Finder approach works"
else
    echo "✗ Finder approach doesn't work"
fi
echo ""

echo "=== Suggestions ==="
echo "If tests failed:"
echo "1. Quit Terminal completely (Cmd+Q)"
echo "2. Open System Settings > Privacy & Security > Full Disk Access"
echo "3. Add Terminal.app"
echo "4. Restart Terminal and run this again"
