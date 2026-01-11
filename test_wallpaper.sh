#!/bin/bash
# Test script to verify AppleScript permissions work

osascript -e 'tell application "System Events" to get name of every desktop'
