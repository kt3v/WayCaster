#!/bin/bash
# Start ydotoold daemon for Waycaster nicely

echo "Configuring permissions for /dev/uinput..."
# This allows the current user to write to uinput without sudo for every command
sudo chmod 0666 /dev/uinput

if pgrep -x "ydotoold" > /dev/null; then
    echo "Killing old instances..."
    sudo pkill ydotoold
    sleep 1
fi

echo "Starting ydotoold as user..."
# Start ydotoold as current user - it will use XDG_RUNTIME_DIR for socket
ydotoold &

sleep 1
echo "ydotoold started successfully!"
echo "Socket should be at: $XDG_RUNTIME_DIR/.ydotool_socket"
