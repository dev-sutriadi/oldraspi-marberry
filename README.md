 # Marberry

A tiny original retro platform game for Raspberry Pi 1 / Alpine Linux. Explore berry fields, jump between platforms, and collect the berry family.

Early prototype: one scrolling level, keyboard movement, jumping, berry collection, score, and a finish marker. Graphics are drawn procedurally into a 320x240 framebuffer; no external sprite packs are required.

Controls: Left/A and Right/D to move; Space/W/Up to jump; Escape to quit.

Build: cargo run --release --bin rmberry; cargo test.

Linux/X11: run from a graphical session with DISPLAY=:0 ./rmberry. X11 client libraries are required.

ARMv6 Alpine artifacts are experimental until tested on a real Raspberry Pi 1. Always verify the published SHA-256 checksum. CI success is not hardware validation.

Roadmap: validate X11 on Pi 1; improve sprites/tiles; add enemies, lives, checkpoints and levels; then publish through the OldRaspi Alpine APK repository after dependencies and install paths are verified.

License: MIT.
