#!/bin/bash
# Start ydotoold daemon for WayCast

if pgrep -x "ydotoold" > /dev/null; then
    echo "ydotoold is already running"
else
    echo "Starting ydotoold..."
    sudo ydotoold &
    sleep 1
    echo "ydotoold started"
fi
