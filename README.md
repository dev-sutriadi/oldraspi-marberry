 # Marberry

A tiny original retro platform game for Raspberry Pi 1 / Alpine Linux. Explore berry fields, jump between platforms, and collect the berry family.

Early prototype: one scrolling level, keyboard movement, jumping, berry collection, score, and a finish marker. Graphics are drawn procedurally into a 320x240 framebuffer; no external sprite packs are required.

Controls: Left/A and Right/D to move; Space/W/Up to jump; Escape to quit.

Build: cargo run --release --bin rmberry; cargo test.

Linux/X11: run from a graphical session with DISPLAY=:0 ./rmberry. X11 client libraries are required.

Install the release binary as the `rmberry` command:
```sh
# Download the ARMv6 archive from the latest GitHub Release, then:
tar -xzf rmberry-armv6-alpine-linux-musleabihf.tar.gz
cd rmberry-armv6
sudo install -m 755 rmberry /usr/local/bin/rmberry
sudo install -m 644 rmberry.desktop /usr/share/applications/rmberry.desktop
DISPLAY=:0 rmberry
```

The executable and installed command name is `rmberry`. The project/game display name remains Marberry.

ARMv6 Alpine artifacts are experimental until tested on a real Raspberry Pi 1. Always verify the published SHA-256 checksum. CI success is not hardware validation.

Roadmap: validate X11 on Pi 1; improve sprites/tiles; add enemies, lives, checkpoints and levels; then publish through the OldRaspi Alpine APK repository after dependencies and install paths are verified.

License: MIT.
