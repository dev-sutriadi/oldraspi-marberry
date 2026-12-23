# Marberry

A tiny original retro platform game for Raspberry Pi 1 / Alpine Linux (ARMv6, armhf). Explore berry fields, jump between platforms, and collect berries.

Early prototype: one scrolling level, keyboard movement, jumping, berry collection, score, and a finish marker. Graphics are drawn procedurally into a 320x240 framebuffer; no external sprite packs are required.

## Controls

- Left / A: move left
- Right / D: move right
- Space / W / Up: jump
- Escape: quit

## Install from GitHub Release

The following command retrieves the newest published release automatically:

```sh
TAG="$(wget -qO- 'https://api.github.com/repos/dev-sutriadi/oldraspi-marberry/releases?per_page=1' | sed -n 's/^[[:space:]]*"tag_name": "\(.*\)",$/\1/p' | head -n1)"
test -n "$TAG" || { echo "Tidak dapat mengambil tag release terbaru" >&2; exit 1; }
ASSET="rmberry-armv6-alpine-linux-musleabihf.tar.gz"
wget "https://github.com/dev-sutriadi/oldraspi-marberry/releases/download/$TAG/$ASSET"
wget "https://github.com/dev-sutriadi/oldraspi-marberry/releases/download/$TAG/$ASSET.sha256"
sha256sum -c "$ASSET.sha256"
tar -xzf "$ASSET"
cd rmberry-armv6
sudo apk add libgcc libx11 libxext libxrandr libxcursor libxinerama libxi
sudo install -m 755 rmberry /usr/local/bin/rmberry
sudo install -m 644 rmberry.desktop /usr/share/applications/rmberry.desktop
DISPLAY=:0 rmberry
```

The executable is dynamically linked to Alpine's musl runtime through `/lib/ld-musl-armhf.so.1`. minifb loads X11 client libraries dynamically, so install the listed X11 packages and `libgcc` on the target device. An active X11 session is required.

## Diagnostic and build

Run `rmberry --self-test` to check that the ARM executable starts without opening an X11 window.

Host-side development checks:

```sh
cargo test --no-default-features --features x11
cargo build --release --no-default-features --features x11
```

The release workflow builds inside an Alpine 3.25 ARMv6 (`linux/arm/v6`, `armhf`) container using Alpine's Rust toolchain. It inspects the ELF attributes, requires `Tag_CPU_arch: v6KZ`, and executes `rmberry --self-test` using `qemu-arm-static -cpu arm1176` with the matching Alpine runtime sysroot.

The QEMU check validates ARM1176 startup and dynamic runtime loading. It does not validate X11 rendering, keyboard input, memory use, or performance on a physical Pi.

## Alpine package

An Alpine APKBUILD recipe is maintained in [packaging/alpine/APKBUILD](packaging/alpine/APKBUILD). The published community repository package is named `rmberry`.

The executable and installed command name is `rmberry`. The game display name remains Marberry.

License: MIT.

## Project responsibilities

See [PROJECT-RESPONSIBILITIES.md](PROJECT-RESPONSIBILITIES.md) for this repository's ownership, work boundaries, release requirements, and hand-off rules within the Raspi + Alpine + Rust App ecosystem.
