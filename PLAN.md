# Port plan — iOS on the Redmi Note 11 (`spes`, SM6225, Adreno 610)

Status: research done (2026-12-17). Nothing has been flashed, wiped or unlocked yet.
Hardware: [docs/research/hardware.md](docs/research/hardware.md) · Ports & references:
[docs/research/ports.md](docs/research/ports.md) · Repo/commit pins: [REFS.md](REFS.md).

## What the research found

- **The phone is already on the tracker**: slug `redmi-note-11`, chip "Snapdragon 680 (SM6225)",
  GPU Adreno 610 / Adreno 6xx, open driver freedreno + Turnip (`msm`), family `ios-sweet`.
- **Two own ports exist.**
  - `AdyaGMD/ios-spes` (`spes` branch, `bdc2682e`) is the working port: iOS 16.7.16 (iPhone X,
    20H392) HFS+ root in `userdata`, started from RAM with `fastboot boot` of the ios-sweet shim.
    Works: Home Screen, GPU-drawn interface on Adreno 610 via Mesa freedreno + HackiOS EAGL bridge
    (60 Hz pacing), FocalTech touch, power/volume keys, brightness, Wi-Fi + Safari, speaker
    (ADSP → WCDR937x → aw87559), most wallpapers. Partly: Metal (opt-in: iOSPlus10 NegroniMetal +
    ios-flame + metal2vulkan/Turnip; slow, glitches). Broken/not started: 90 Hz, video/mediaserverd
    (software H.264), Bluetooth, battery/charging (placeholder), cellular, camera, vibration, USB.
  - `MsD0S2000/hakios-spesnel` (fork of HakiOS `oosexgang/hakios-xnu-kernel`, `e43c218f`) has an
    XNU 12377 / iOS 27.2 kernel + UEFI loader built for `spesn`, **system image building, never
    booted**. Track as a second reference, not the base.
- **Closest ports on the same chip (SM6225 / 680 / 685, all Adreno 610)**:
  - `MakrSas/ios-topaz` @ `topaz` — Redmi Note 12 4G; the direct parent of ios-spes. Boot shim,
    ARMv8.0 Gold-only boot, FocalTech touch, TopazModem Wi-Fi, battery gauge, MDP scanout.
  - `taynotfound/ios-rain` @ `rain` (`95dc4cba`) — Redmi 10C; same SoC, **36–49 fps GLES**,
    USB live log (`sweetusb=2/3`), battery gauge + charging, vibration, RTC, video/mediaserverd fix,
    GPU memory-pool split, hfs-grow.
  - `DEV-AdriBOT/hakios-device-sapphiren` @ `71fea187` — Redmi Note 13 4G HackiOS Khaje layer
    (A610 without GMU, ARMv8.0 notes).
  - `dipa-studio/ios-sweet` @ `main` — root project (Redmi Note 10 Pro, SM7150).
- **GPU code that fits**: Adreno 610 has no GMU; GLES through Mesa freedreno is the proven path
  (36–49 fps on Redmi 10C, 25–35 fps on topaz; spes' Metal is opt-in and slow). Metal code to read:
  iOSPlus10 NegroniMetal, ios-flame frontend, metal2vulkan + Turnip (`TU_DEBUG=noconform`), HakiOS
  `docs/reference/metal.md` (A642L), sunfish (A618) native Metal.
- **Known failures already documented** (tracker `gpu-issues`): white widgets = missing hardware HEVC
  encoder for CMPhoto (fix: AppleVideoToolboxParavirtualizationDriver backed by Android MediaCodec
  via oneios-encoder; spes' mediaserverd video crash is the same missing-encoder problem → area
  `video-encode`); black UI = failing Metal path draws black (keep widgets on the GLES/CPU path
  until Metal covers them); GPU fault/OOM = recover and log, bound the GPU pool.
- **Debug tooling**: ios-sweet already has a USB CDC-ECM console (`sweetusb=2`, host 192.168.7.1,
  console streamed to UDP 5140, patches 0072–0077) and a persistent console ring on userdata
  (`SWEETLOG`, patch 0047), the same design as iOSPlus10/Akshay's negroni (`README-bootlog.md`,
  `0367-negroni-bootlog.patch`, `README-panic.md`, `0360-negroni-panic-usb.patch`, `usblog.sh`,
  `docs/usb-network.md`, `README-usb.md`) and its host CLI `op10tool` (ctl over UDP 5141, bootlog,
  panic). OneiOS `oneios-tool` covers the adb/hosted path (`phone log --follow`, `ioslog`). The
  spec's `ios-spes` notes say the **kernel USB driver is disabled on spes** — enabling it (Femto
  USB2 PHY) is part of wiring the live log.

## Base repository and branch

- **Fork base: `AdyaGMD/ios-spes`, branch `spes`** (`bdc2682efd6398f61185eab398361b066bf93794`),
  the only port that boots this phone. It is itself a fork of `MakrSas/ios-topaz` (`topaz`), which
  ports `dipa-studio/ios-sweet` (`main`).
- **Fork: `novaarhum/ios-spes` branch `spes`** (pushed; first commit `771eef4`, upstream `bdc2682e`).
  Remote `upstream` = AdyaGMD/ios-spes; `origin` = `https://github.com/novaarhum/ios-spes.git`.
  References cloned beside it in `references/` (gitignored): `ios-rain`, `ios-topaz`, `ios-sweet`,
  `hakios-device-sapphiren`, `ios-flame`.
- Lineage for the tracker: `fork-of AdyaGMD/ios-spes`; `uses` `taynotfound/ios-rain`,
  `MakrSas/ios-topaz`, `dipa-studio/ios-sweet`, `oosexgang/hakios-xnu-kernel`,
  `akshaynexus/iOSPlus10`, `akshaynexus/OneiOS`, `NWylynko/ios-flame`.

## One debug CLI: `spesctl` (in `tools/spesctl`, first commit)

Rust (Cargo, `clap` only), wraps the two upstream CLIs instead of reimplementing them:
`op10tool` (iOSPlus10; native USB boot) and `oneios-tool` (OneiOS; adb/hosted boot).

| Command | Native backend (this port) | Hosted backend (OneOS on One UI) |
| --- | --- | --- |
| `spesctl boot-log [--file F]` | `op10tool bootlog [--file]` | `oneios-tool phone log --file xnuhost --tail 200 [--save]` |
| `spesctl panic [--file F]` | `op10tool ctl log` → extracts the `panic(cpu …` section (USB stays alive after a panic) | `oneios-tool phone log --file xnuhost --filters panic` |
| `spesctl log [--follow] [--save F]` | UDP 5140 live stream when the kernel pushes, else polls `op10tool ctl log` | `oneios-tool phone log [--follow] [--file] [--list]` |
| `spesctl ctl ping\|log\|bootlog\|settime\|bootloader …` | `op10tool ctl …` (UDP 5141) | refused (use `phone`) |
| `spesctl phone stage image DIR` etc. | `oneios-tool phone …` (adb staging) | same |
| `spesctl tool op10tool\|oneios-tool …` | raw passthrough | raw passthrough |
| `spesctl doctor` | backend detection + which wrapped binaries are installed | |

`--backend auto` picks hosted when `adb get-state` says a phone is booted in Android, otherwise
native. Install wrapped CLIs: `cargo install --git https://github.com/akshaynexus/iOSPlus10 op10tool`
and `cargo install --git https://github.com/akshaynexus/OneiOS oneios-tool`.

## Boot debugging wired in before the first boot

1. Kernel side (ios-spes `xnu/patches/`): keep the persistent console ring (0047/sweetlog) on
   `userdata`; add the iOSPlus10 boot-log ideas from `0367-negroni-bootlog.patch` (8 slot ring,
   superblock, boot counter, end marks halt/restart, PON reset summary, SpringBoard mark) adapted to
   `SWEETLOG` area at the end of `userdata`; port `0360-negroni-panic-usb.patch` (keep the USB link
   alive after a panic, `ctl` still answers, panic written to the log ring polled); enable
   `sweetusb=2` (0072–0077 CDC-ECM console to UDP 5140 + `sweetusblog`) by bringing up the Khaje
   Femto USB2 PHY (currently disabled on spes); keep the framebuffer console on for panics.
2. Boot args in the first diagnostic image: `debug=0xc serial=3 cpus=4 keepsyms=1 sweettouch=0
   sweetkeys=0 sweetscan=backbo sweetlog=1 sweetusb=2 -noprogress` (read-only RAM diagnostic first,
   then the graphics image built by `tools/build-spes-ios-graphics.sh KERNEL LIVE_FDT`).
3. Host side: `spesctl log --follow` / `spesctl boot-log` / `spesctl panic` / `spesctl ctl ping`.
4. For the hosted/HakiOS iOS 27 path, the adb channel is `oneios-tool phone log --follow`
   (`xnuhost.log`, `dmesg`, `/data/local/tmp/oneios/logs`) and OneiOS Studio's log workbench
   (`tools/oneios-gui`); `spesctl --backend hosted …` wraps it. Read:
   `docs/booter.md`, `kernel/patches/oneios-hosted/README.md`, `tools/oneios-tool/README.md`.

## Order of work

Each step ends with a tracker status update (`status-set`, source = pushed commit/log) and a
`NOTES.md` handoff. Destructive steps (unlock, userdata write) need an explicit yes from the user.

0. **Preconditions (user actions)**: unlock the bootloader (Mi Unlock — Xiaomi account binding +
   waiting period; **wipes the phone**); `gh auth login` so the repo fork/push and tracker claim can
   happen; confirm tracker prefs. Backup the phone first.
1. **Memory map and board details** — live FDT from recovery (`adb exec-out su -c 'cat
   /sys/firmware/fdt' > dtb/spes-live.dtb`, never the stock vendor_boot DTB), `tools/mkadt.py
   --device spes --memory-dtb LIVE.dtb`, `tools/spes_memory.py` (3 GiB at `0x1_00000000`),
   `tools/mkpayload.py` cmdline, `shim/build.sh` (BOOT_HEADER_VERSION=3). RAM-only diagnostic
   (`tools/build-spes-diagnostic.sh`) to prove XNU + PID 1 + console. Follow: ios-spes README
   "RAM-only first-boot diagnostic", `docs/SPES-UPSTREAM-20261021.md`; ios-topaz memory table;
   ios-rain GPU pool layout. Risk: wrong memory range → hang; nothing flashed, `fastboot boot` only.
2. **Screen** — MDP scanout (0116, 0109 direct scanout, 0111/0112 panel off/on, 0121, 0124),
   60 Hz modes (0106), backlight (0122/0123/0125/0126/0145/0146). Keep `sweetfb_noconsole=1` once
   GUI starts. 90 Hz is broken (panel switches, drawing/touch stops) — stay at 60 Hz. Risk: DSI
   hangs, keep Power+Vol-Down to fastboot.
3. **Storage** — UFS host driver read-only probe first (`spesufsprobe=1`, patch 0090), then build
   the iPhone X 16.7.16 HFS+ root on macOS (`tools/mkiosroot-macos.sh`,
   `tools/sweet-root-tweaks.py`, `img2simg`), **flash to `userdata` (erases Android data — ask)**,
   `fastboot boot shim/out/shim-boot.img` with `rd=ufsroot0 ufsrw=1 rootrw=1`. Follow ios-rain
   1034/1040 (`hfs-grow`) later. Risk: data loss; never touch boot/vendor_boot/modem/persist.
4. **Touch and buttons** — FocalTech at 0x38 on i2c-1, AVDD GPIO98 SOUTH (0088/0093),
   `sweettouch=1`, PMIC keys `sweetkeys=1` (0096), diagnostics 0091/0086/0087. Follow ios-topaz
   0083–0087 FT5452 driver, ios-rain 0962–0984 for reliability patterns.
5. **GPU acceleration** — GLES first: patches 0100/0102 (persistent A610 backend, queued
   submissions, fences), 0104/0108 IOSurface client memory, 0105 presenter, 0107 GPLL0 clock,
   0154 frame pacing; build userland with `tools/build-spes-ios-graphics.sh` and Mesa/Turnip mac
   builders; then take ios-rain's fps work (`gpu=1 gpu_mhz=600`, GPU pool split) and measure fps.
   Then Metal opt-in: 0156–0167 host import + Turnip; iOSPlus10 NegroniMetal, ios-flame,
   metal2vulkan; watch the reverted 0168 and the 0169 cached-PTE experiment. Known issues: black UI
   from failing Metal (keep WidgetRenderer on GLES/CPU), white widgets/video from missing HW HEVC
   (record as `video-encode`; fix path = oneios-encoder/MediaCodec like OneiOS
   `codec/README.md`), GPU faults recover instead of hanging. Risk: slowdowns/glitches; test each
   change from RAM.
6. **Wi-Fi** — `modem=1 wifi=1`: patches 0098/0099/0110/0113 (TrustZone PAS, GLINK/QRTR, WLFW,
   WMI/HTT, WLFW MSA ready, en0/Apple80211). Cross-read ios-topaz 0113–0130 and ios-rain 1015
   (WCN3950), hakios-device-sapphiren WLAN survey (WCN3990 MSA rejection on HakiOS) — spes already
   joins WPA2 and Safari works on ios-spes. Risk: modem boot crashes; keep modem_a untouched.
7. **Audio** — ADSP boot + APR (0115/0117), WCD937x stage 1–3 (0142–0153), amps 0128–0150,
   RedwoodAudio HAL `tools/build-spes-audio-hal.sh`, `spesvol` limiter. Then microphone (untested)
   and video/HEVC encode service (video-encode area). Risk: amp damage is unlikely but power
   sequencing errors cost reboots.
8. **Sensors and extras (later)**: battery gauge/charging, vibration (0114 probe; ios-rain 0991
   pattern), Bluetooth (WCN3990 BT), cellular data, camera, USB live log. Record features with
   `feature-add` only when a log shows them working.

## Tracker (registered 2026-12-17)

- `login` as `novaarhum` (gist proof); prefs written to `~/.config/iosonand/agent-prefs.json`:
  `updates: ask`, `posts: ask`.
- `repo-add novaarhum/ios-spes --device redmi-note-11 --branch spes` — claim id 86, fork id 807,
  verified `fork-claim`, maintainer `novaarhum`, mode `native`.
- `repo-lineage`: `fork-of AdyaGMD/ios-spes`; `uses dipa-studio/ios-sweet`, `MakrSas/ios-topaz`,
  `taynotfound/ios-rain`, `oosexgang/hakios-xnu-kernel`, `akshaynexus/iOSPlus10`,
  `akshaynexus/OneiOS` (notes point at REFS.md).
- **No `status-set` yet**: the phone's area rows already carry the evidence from AdyaGMD/ios-spes
  and MsD0S2000/hakios-spesnel (gles gpu works, touch/wifi works, metal in-progress, boot
  in-progress, audio broken, haptics broken). This fork has not booted the phone yet, so no area
  changed; per skill rule 5 nothing is overwritten with a weaker claim. After the first RAM-only
  diagnostic, update `boot` (and any area the log proves) with the public log/commit link, with
  the user's yes (prefs `ask`). Known GPU issues (`white-widgets`/video-encode, `black-ui`,
  `gpu-fault`) get `gpu-issue-add` only once observed on this phone; images always asked first.

## Risks

- **Bootloader unlock wipes the phone and needs Mi account binding** (Mi Unlock, waiting period).
- **Installing the iOS root erases `userdata` (Android + apps + data)** — only after explicit yes.
- Nothing is flashed to boot partitions: every test is `fastboot boot` from RAM; a bad image needs
  only Power + Volume Down → fastboot. Avoid `fastboot flash` unless explicitly agreed.
- 90 Hz panel state freezes drawing/touch; stay 60 Hz.
- Apple's files and vendor firmware are never committed; dumps with serial/IMEI stay out of git.
