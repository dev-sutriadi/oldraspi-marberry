# Marberry

A tiny original retro platform game for Raspberry Pi 1 / Alpine Linux (ARMv6, armhf). Explore berry fields, jump between platforms, and collect berries.

Early prototype: one scrolling level, keyboard movement, jumping, berry collection, score, and a finish marker. Graphics are drawn procedurally into a 320x240 framebuffer; no external sprite packs are required.

## Controls

- Left / A: move left
- Right / D: move right
- Space / W / Up: jump
- Escape: quit

## Install from GitHub Release

Use the latest release tag shown on the [Releases page](https://github.com/dev-sutriadi/oldraspi-marberry/releases):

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

The binary statically links the musl C runtime. minifb loads X11 client libraries dynamically, so install the listed X11 packages on the target device. An active X11 session is required.

## Diagnostic and build

Run `rmberry --self-test` to check that the ARM executable starts without opening a window.

Build on a supported development host:

```sh
cargo test --no-default-features --features x11
cargo build --release --no-default-features --features x11
```

The release workflow cross-compiles for `arm-unknown-linux-musleabihf`, sets the ARM1176 CPU baseline, checks `Tag_CPU_arch: v6`, and runs the binary under QEMU with `-cpu arm1176`.

The QEMU check validates CPU instruction compatibility and dynamic runtime loading; it does not validate the actual X11 display, input, or performance on a physical Pi.

## Alpine package

An Alpine APKBUILD recipe is maintained in [packaging/alpine/APKBUILD](packaging/alpine/APKBUILD). The published community repository package will be named `rmberry`.

The executable and installed command name is `rmberry`. The game display name remains Marberry.

License: MIT.
