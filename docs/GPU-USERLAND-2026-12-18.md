# 2026-12-18 — GPU userland built on macOS CI and staged into the Linux-built root

This change prepares the GPU userland for the fresh iPhone X 16.7.16 (20H392) HFSX root. The
libraries and the patched `backboardd` are installed in the offline root image, and a matching
graphics boot image is built on the host. Nothing here has been flashed or booted yet.

## Userland build on the GitHub Actions macOS runner

The development host has no Mac, so `.github/workflows/userland.yml` (commit `b8d4109`) ran the
existing macOS scripts on `macos-15`:

- Run: <https://github.com/novaarhum/ios-spes/actions/runs/50274924373> — **success**.
- Pinned inputs: HackiOS userland `oosexgang/hackios-xnu-userland`
  `906425b75e02b4f99eb5d7bb1ef7c9583472d772`; Mesa 25.0.7 tarball
  `https://archive.mesa3d.org/mesa-25.0.7.tar.xz`
  sha256 `592272df3cf01e85e7db300c449df5061092574d099da275d19e97ef0510f8a6`.
- Tools: bison, flex, ninja, Xcode iOS SDK, Python venv with `meson==1.7.2`, `mako`, `pyyaml`,
  `packaging`.
- Artifact `spes-userland` downloaded to `~/.cache/spes-userland/spes-userland/`:

| File | Size | sha256 | Install target |
| --- | ---: | --- | --- |
| `libOSMesa.8.dylib` | 18,407,840 B | `763ee63651f83f18a47c3c4977241721aaae7a65f23e1c65b054524bd385d0cd` | `/redwood/lib/libOSMesa.8.dylib` |
| `libredwood-gl.dylib` | 563,536 B | `ac18913927a4872685eb9ebe19dcca0478970e93ee36c0aa12c256e01e17c522` | `/redwood/lib/libredwood-gl.dylib` |
| `RedwoodAudio.driver/RedwoodAudio` | 87,232 B | `2bfaaab1dc7e6a7548120c441b1be31b99af1f11ab50c30417ca5747b29df034` | built, **not installed** |

`libOSMesa.8.dylib` has install name `/redwood/lib/libOSMesa.8.dylib` and is a thin arm64 Mach-O
built with the Mesa `softpipe,freedreno` drivers (A610 bank bit 14). `libredwood-gl.dylib` is the
guarded HackiOS EAGL bridge (`libredwood-gl` install name, depends on
`/redwood/lib/libOSMesa.8.dylib`). The CI build logs are in the artifact's `logs/` directory
(`build.log`, `eagl.log`, `audio.log`).

## `backboardd` staging on Linux

The stock root's `/usr/libexec/backboardd` (1,184,848 B,
sha256 `7aa6f8bf5ea2c3634fb8c8916a4e9c3c84508de78eccf57ca65c1ae4f676267c`, ad-hoc signature,
identifier `com.apple.backboardd`, 80 entitlements) was copied out and staged with the same weak
dependency `/redwood/lib/libredwood-gl.dylib` that `tools/stage-spes-eagl.py` adds. On Linux there
is no Apple `codesign`, so the binary was signed with `rcodesign` from
`indygreg/apple-platform-rs` `apple-codesign/0.29.0` (x86_64-linux-musl tarball sha256
`dbe85cedd8ee4217b64e9a0e4c2aef92ab8bcaaa41f20bde99781ff02e600002`) and the original
entitlements XML was read from the original code-signature `SuperBlob` (slot 5, type
`0xfade7171`; the XML payload is 7,723 B). The binary also contains an unrelated embedded XML
plist in `__TEXT`; it is **not** the signature's entitlements blob.

- Result: staged `backboardd` 1,172,512 B,
  sha256 `3139cf83e60fce6e414d88f5db886843c8679a7fda5ccdd2617a15a1c9878f21`.
- Signature inspection with `rcodesign print-signature-info`: `CodeSignatureFlags(ADHOC)`,
  identifier `com.apple.backboardd`, `ExecutableSegmentFlags(MAIN_BINARY)`, and parsed
  entitlements equal to the original (80 keys). `rcodesign verify` reports its known ad-hoc CMS
  error on both the CI-built libraries and this binary; final acceptance is AMFi on the phone.
- The staging procedure printed no error; the installed copy was read back byte-for-byte in the
  guest (hashes above).

## Offline edits to the HFSX root (QEMU/KVM Linux guest)

The raw 16 GiB HFSX image was mounted read-write in the Alpine guest with
`mount -t hfsplus -o force /dev/vda /mnt` (never on the phone):

1. Saved a pre-GPU raw backup `~/.cache/spes-ios-root-pre-gpu.img`
   (17,179,869,184 B, sha256 `104989acdd064fd3d39f55550d6876be7a807d0e0cc1ac931d1210c1e0aa43ad`).
2. Created `/redwood/lib` (`0:0`, `0755`) and installed both libraries (`0:0`, `0755`).
3. Installed the staged `backboardd` atomically over `/usr/libexec/backboardd` (`0:0`, `0755`).
   In-guest `sha256sum` readback matched the three hashes above.
4. Unmounted, synced, and shut the guest down.

Resulting images:

- Raw root `~/.cache/spes-ios-root.img`: 17,179,869,184 B, sha256
  `9e0c4f5c772b8c286c689d8a9626ed1b57d9bc63360565896b2073f388b40324`.
- Android sparse flash image `~/.cache/spes-ios-root-gpu.simg`
  (`op10tool img2simg`): 12,160,048,712 B, sha256
  `a57e995107b28563087aa0acba2bc57184ae661756701167f40b0d157d8d37a5` (4,194,304 blocks,
  11,596 MiB raw, 94,388 FILL chunks, 1,131,249 DONT_CARE chunks; 3,047 HFS+ hole blocks written
  as zero FILL).

`~/.cache/spes-ios-root.simg` (sha256
`c9059c1cdcaf70ec3fc6b1823274bf9791ab4e3496f7509c9dbae0a0de7f16af`) and
`~/.cache/spes-ios-root-pre-gpu.img` remain the rollback to the previously booted root.

## Graphics boot image (host-only)

Built with the existing script and the AOSP `mkbootimg.py`:

```sh
MKBOOTIMG="$PWD/research/mkbootimg/mkbootimg.py" CROSS_COMPILE=aarch64-linux-gnu- \
  bash tools/build-spes-ios-graphics.sh xnu/out/kernel.development.sweet dtb/spes-live.dtb
```

- Output: `shim/out/spes-ios-graphics.img`, 17,735,680 B, sha256
  `13767ca38a83debd5b9579d4c904e41d18bd5d518ceff60e09daa0763172ae3f`.
- Kernel: `xnu/out/kernel.development.sweet`, sha256
  `12d4f77736ec7d5fddff6512a1be290c93b2721ea62035c91b7a634bcef39ca7`; live FDT.
- Command line: `cpus=6`, `sweetfb_hz=60`, `spesgpu=1`, `spesgpuprobe=1`, `spesgpu_mhz=300`,
  `glsync=1`, `sweetkeys=1`, `sweethw=0`, `sweetlog=1`, `sweetfb_noconsole=1`, plus a
  `wlan_mac=` derived from the live FDT (value not recorded here).

## Flashed, booted and logged

On 2026-12-18, after explicit user approval, the phone was rebooted from OrangeFox recovery to
fastboot and `userdata` was written with `~/.cache/spes-ios-root-gpu.simg`:
`fastboot -S 512M flash userdata ...` wrote all 24 sparse chunks OKAY in 286.363 s
(`research/flash-userdata-gpu.log`; only the usual harmless `super` AVB fetch warning appeared).
Then `fastboot boot shim/out/spes-ios-graphics.img` reported `Sending 'boot.img' (17320 KB) OKAY
[0.374s]`, `Booting OKAY [0.327s]` (`research/boot-gpu-20261218.log`). The phone reached the
Home Screen; the owner reported it "feels only a bit faster", the lock-screen clock looks better
and Control Centre icons look glitched. A fresh SWEETLOG was pulled through OrangeFox recovery
and analysed in `docs/GPU-BOOT-2026-12-18.md`: the FD610 Mesa GPU path ran (renderer=FD610,
shader pass, 0 GL errors) and median touch-to-swap latency dropped from 140.6 ms to 45.2 ms,
still on 4 of 6 selected CPUs.

## Not done yet

- The Control Centre icon glitch was not explained by the boot log (0 GL errors); a visual
  description/photo and a `glcensus=1 glframes=1` diagnostic boot are needed.
- `RedwoodAudio.driver` is built but not installed; the HAL plug-in layout was not changed and no
  audio boot arguments are in the image.
- Smoothness is improved but not fully resolved (median 45.2 ms touch-to-swap; 4/6 CPUs
  initialized; CPU-side Mesa work dominates). No tracker update was made from this step.
