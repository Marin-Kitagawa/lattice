<p align="center"><img src="assets/brand/logo_lattice.png" alt="Lattice logo" width="96"></p>

# Lattice on Android (arm64)

Lattice is a desktop GPUI application. The GPUI platform crate that this build pins
(`gpui-pre-platform` 0.3.15) has **no native Android backend**, so there is no honest APK to
produce from this tree yet. Native mobile support is being worked on upstream through
`gpui-pre-mobile`, which currently targets an older GPUI snapshot than Lattice uses.

Until those versions meet, the real Lattice UI runs on Android through **Termux:X11** and a
**proot-distro Ubuntu** userland. That is what the Android release asset is:

```
lattice-<tag>-android-arm64-termux.tar.gz
├── lattice            # the same app, compiled for aarch64 Linux
├── run-lattice.sh     # sets DISPLAY=:0 and launches it
├── README-ANDROID.md
└── README.md
```

It is built natively on an arm64 Ubuntu runner, so the X11 / Vulkan / font stack is the real
one, not a cross-compiled approximation.

## 1. Install Termux and Termux:X11

Install both from F-Droid (the Play Store builds are outdated and cannot talk to each other):

- Termux — <https://f-droid.org/packages/com.termux/>
- Termux:X11 — <https://f-droid.org/packages/com.termux.x11/>

Open **Termux:X11** once so its display server is available.

## 2. Create an Ubuntu userland

In Termux:

```sh
pkg update
pkg install proot-distro
termux-setup-storage
proot-distro install ubuntu
proot-distro login ubuntu
```

## 3. Install the runtime libraries and unpack Lattice

Still inside the Ubuntu shell (`root@localhost`):

```sh
apt update
apt install -y \
  libx11-xcb1 libxcb1 libxcb-randr0 libxcb-xfixes0 \
  libxcb-shape0 libxcb-xkb1 libxkbcommon0 libxkbcommon-x11-0 \
  libwayland-client0 libfontconfig1 libfreetype6 libasound2t64 \
  libvulkan1 mesa-vulkan-drivers curl

mkdir -p /root/lattice
cd /root/lattice
tar -xzf /sdcard/Download/lattice-<tag>-android-arm64-termux.tar.gz
chmod +x lattice run-lattice.sh
```

On Ubuntu 22.04 the ALSA package is `libasound2` instead of `libasound2t64`.

If `/sdcard` is not visible inside the Ubuntu shell, bind it explicitly from Termux:

```sh
proot-distro login ubuntu --bind /sdcard/Download:/mnt
```

and unpack from `/mnt/...` instead.

## 4. Run it

Make sure Termux:X11 is open in the background, then:

```sh
cd /root/lattice
./run-lattice.sh
```

`run-lattice.sh` exports `DISPLAY=:0` and starts the app inside the Termux:X11 surface. The
first launch creates `lattice.db` beside the binary.

## Notes

- A Vulkan-capable GPU/driver is required, exactly as on Linux desktops. Mesa's software
  fallback is slow but works if the device driver is missing.
- Touch input arrives as a pointer through Termux:X11. The desktop layout is dense; a tablet or
  DeX-style display is much more comfortable than a phone.
- Snapshots and cloud-folder sync work unchanged (the Profile page is reachable from the
  sidebar). WebDAV additionally needs `curl`, installed above.
- **Profile → Updates** also works in Termux: when `TERMUX_VERSION` is present, the updater picks
  the `android-arm64-termux` asset, replaces the binary in place and relaunches it.
- This asset is **not** an APK and cannot be installed by tapping it. It is a tarball for the
  Termux route described here.

When `gpui-pre-mobile` tracks the GPUI snapshot used by `gpui-kit`, a native APK job can replace
this bundle. The workflow is already separate (`release-android.yml`), so that change will not
affect the Windows, Linux or macOS pipelines.
