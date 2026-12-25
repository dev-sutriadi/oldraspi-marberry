# Ruztpi Marberry (`rmberry`)

A tiny original retro platform game for Raspberry Pi 1 / Alpine Linux (ARMv6, armhf). Explore berry fields, jump between platforms, and collect berries.

Six stages, from a quiet first one to a fight with a giant spider, and three secret routes along the way. All artwork is original and lives in `src/art.rs`; it is drawn into a 320x240 framebuffer, so no image files are needed.

## Controls

- Left / A: move left
- Right / D: move right
- Space / W / Up: jump
- Down / S: go into a hole, or out onto the water
- X / J / Ctrl: throw a stone
- F11 / F / Alt+Enter: full screen on or off (`rmberry --fullscreen` starts in full screen)
- Enter: next level, try again, or play again
- Escape: leave full screen, then quit

## Enemies and help

Enemies appear from level 2: caterpillars that inch along, beetles that take off for a moment, and flies that go left and right. Jump on one from above, hit it with a stone, or keep out of its way. Touching one costs one of three hearts, and so does falling into the water. A bag holds 5 stones. A star lets the hero pass through enemies for 8 seconds.

## Secret routes and the boss

Stages 3, 4 and 5 each hide a way into another place: an ant nest of low tunnels and wide chambers, full of quick ants, islands in the sky reached on a cloud, and leaves floating on the water with darting dragonflies. In the sky, gusts of wind can blow the hero off a cloud, and mosquitoes strike straight down or up. A down arrow marks a way in that needs the Down key. Leaving a secret route brings the hero back to the stage, past the way in.

Each route holds one thing that helps against the spider in stage 6: a shield (three hits), a heavy stone (double damage) or nectar (a slower, weaker spider). The spider sprays web from its rear, which holds the hero fast, and lunges with its pincers. It can be beaten without any of these.

`rmberry --level 3` starts at level 3.

## Install from GitHub Release

The following command retrieves the newest published release automatically:

```sh
ASSET="rmberry-armv6-alpine-linux-musleabihf.tar.gz"
URL="https://github.com/dev-sutriadi/oldraspi-marberry/releases/latest/download"
wget "$URL/$ASSET" "$URL/$ASSET.sha256"
sha256sum -c "$ASSET.sha256"
tar -xzf "$ASSET"
cd rmberry-armv6
sudo apk add libgcc
sudo install -m 755 rmberry /usr/local/bin/rmberry
sudo install -m 644 rmberry.desktop /usr/share/applications/rmberry.desktop
DISPLAY=:0 rmberry
```

The executable is dynamically linked to Alpine's musl runtime through `/lib/ld-musl-armhf.so.1`. The only package it needs is `libgcc`; it talks to the X server directly (x11rb) and needs no X11 client libraries. An active X11 session is required, at 16-bit or 24-bit colour. The X server must have the RENDER extension, which Xorg has by default. The window opens at 640x480, or 320x240 on small screens, and the picture grows in whole steps with the window.

## Versions

The version in `Cargo.toml` is the release version. Raise it in the change that should be released: the second number for new features or looks, the third for fixes. A push to `main` then publishes tag `vX.Y.Z`; without a new version nothing is released.

## Diagnostic and build

Run `rmberry --self-test` to check that the ARM executable starts without opening an X11 window.

Host-side development checks:

```sh
cargo test
cargo build --release
scripts/x11-smoke.sh 16 target/release/rmberry   # needs Xvfb
```

The release workflow builds inside an Alpine 3.25 ARMv6 (`linux/arm/v6`, `armhf`) container using Alpine's Rust toolchain. It inspects the ELF attributes, requires `Tag_CPU_arch: v6KZ`, and executes `rmberry --self-test` using `qemu-arm-static -cpu arm1176` with the matching Alpine runtime sysroot. It then opens the game on a virtual 16-bit X server, the colour depth of the Raspberry Pi image, and checks that it draws and keeps running.

The QEMU checks do not validate keyboard input, memory use, or performance on a physical Pi.

## Alpine package

An Alpine APKBUILD recipe is maintained in [packaging/alpine/APKBUILD](packaging/alpine/APKBUILD). The published community repository package is named `rmberry`.

The executable and installed command name is `rmberry`. The game display name remains Marberry.

License: MIT.

## Project responsibilities

See [PROJECT-RESPONSIBILITIES.md](PROJECT-RESPONSIBILITIES.md) for this repository's ownership, work boundaries, release requirements, and hand-off rules within the Raspi + Alpine + Rust App ecosystem.
