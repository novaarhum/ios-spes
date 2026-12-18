# Ports, drivers and references for Redmi Note 11 (`spes`)

Tracker pages: <http://hackios.appaiproxy.com/device/redmi-note-11> (slug `redmi-note-11`).
Tracker queries run 2026-12-17 with `references --device redmi-note-11`, `--chip SM6225`,
`--gpu "Adreno 610"`, `porting --codename spes` (no records), `gpu-issues`.

## Same phone (`redmi-note-11`, tracker status)

| Area | State | Detail | Source |
| --- | --- | --- | --- |
| boot | in-progress | HakiOS (xnu-12377, Darwin 27.2) built end-to-end for spesn from the phone's own FDT; loader.efi 94,208 B with iPhone12,1 24B119 identity; system image still building; boot not attempted yet | `MsD0S2000/hakios-spesnel` `docs/PORTING-spesn.md` @ e43c218f |
| gles / gpu | works | GPU-drawn interface on Adreno 610 through Mesa freedreno + HackiOS EAGL bridge; Safari renders on GPU | `AdyaGMD/ios-spes#readme` |
| metal | in-progress | Opt-in: backboardd through iOSPlus10's NegroniMetal plug-in, ios-flame frontend, metal2vulkan over Turnip on A610; blur works, some glitches, slow; Earth wallpapers still need Metal | `AdyaGMD/ios-spes#readme` |
| touch, wifi | works | boots to iOS interface (iOS 16.7.16), touch, buttons, Wi-Fi + Safari | r/hackios 2026-10-21 / 2026-10-25 |
| audio | broken | mediaserverd crash (video, software H.264); speaker sound works in the spes README with ADSP + WCD937x + aw87559 amps | r/hackios 2026-10-25; ios-spes README |
| haptics | broken | vibration is a next step | r/hackios 2026-10-25 |

Own ports on the tracker:
- **`AdyaGMD/ios-spes`** branch **`spes`** @ `bdc2682e` — experimental ios-sweet/topaz fork. iOS 16.7.16
  (iPhone X, 20H392) HFS+ root in `userdata`, `fastboot boot` of the shim (boot image v3/v4, RAM only).
  Works: boot to Home Screen, GPU-drawn interface (GLES, 60 Hz frame pacing), touch (FocalTech),
  power/volume keys, brightness, Wi-Fi (modem+WLAN firmware via TrustZone, `modem=1 wifi=1`),
  Safari, speaker (ADSP → WCD937x → aw87559), most wallpapers. Partly: Metal (opt-in, slow),
  video playback (mediaserverd crash in software H.264). Not working: 90 Hz, microphone (untested),
  Bluetooth, battery gauge/charging (placeholder service), cellular, camera, vibration, USB
  (driver disabled on spes). 169 numbered patches in `xnu/patches/` (0001–0169). Host tests in `tests/`.
- **`MsD0S2000/hakios-spesnel`** branch `common` @ `e43c218f` — fork of `oosexgang/hakios-xnu-kernel`
  (HakiOS), iOS 27.2 / Darwin 27 tooling for `spesn`: device package from the live FDT, kernel built,
  loader built, system image **building**, **boot not attempted**. Uses its own UEFI loader
  (`hakiOS` boot path), no `fastboot boot` of ios-sweet shim; iBoot-identity iPhone12,1.

## Same chip — SM6225 / Snapdragon 680 & 685 (all Adreno 610, freedreno/Turnip)

| Device (slug) | What works | GPU stack | Repo(s) to read |
| --- | --- | --- | --- |
| Redmi Note 12 4G (`redmi-note-12-4g`) | audio, battery, boot, gpu, touch, wifi | GLES via Mesa freedreno (A610); 25–35 fps in animations | `MakrSas/ios-topaz` @ `topaz` — **direct parent of ios-spes**, patches 0080–0099 (ARMv8.0 Gold-only boot, FocalTech FT5452 touch, TopazModem Wi-Fi, battery gauge 0091, MDP direct scanout) |
| Redmi 10C (`redmi-10c`) | audio, boot, gles, gpu, touch, wifi; battery/bluetooth/modem in progress | **36–49 fps** Adreno 610 freedreno (`gpu=1 gpu_mhz=600`); GPU pool split 448 MB + 384 MB for 4 GB; Metal runs per porter (no video), tracker metal=broken | `taynotfound/ios-rain` @ `rain` @ `95dc4cba`, patches 0960+ — **richest recent SM6225 fork**: USB live log `sweetusb=2/3` (1006/1007), battery gauge SH366101 (0997–1002), charging, vibration, RTC, video/mediaserverd fix (1040/1045), wallpaper persistence (1013), hfs-grow, `sweetfb_hwscale` |
| Redmi Note 13 4G (`redmi-note-13-4g`) | audio, battery, bluetooth, boot, gpu, modem, touch, wifi (HakiOS registry), Darwin 22.5.0 + iOS 16.5 | HackiOS darwin/userland; A610 without GMU, GLES via Mesa (FD610), Metal incomplete | `DEV-AdriBOT/hakios-device-sapphiren` @ `71fea187`, `Angelpro09xd/hakios-xnu-kernel`, `oosexgang/hakios-xnu-kernel` @ `common` — Khaje layer, HAKIOS_ARMV8_0=1, vtimer=0x13, FocalTech 0x38; its own README is more conservative (Wi-Fi not functional, audio no) |
| FiiO JM21 (`fiio-jm21`) | boot, wifi, GPU/display/touch/power/USB-monitor reference | HakiOS export with Adreno 610 and precise touch/CPUID work; broader subsystem claims in README are not independently boot-verified in `BUILD-STATUS.md` | `soumarcelino/fiio-jm21-xnu` (HakiOS; reference, not a drop-in driver port) |
| Redmi Note 12 4G / `topaz` (`MakrSas/ios-topaz`) | boot, Wi-Fi, GPU, touch, battery, charger, display, audio | Closest SM6225 sibling: exact Adreno 610/FocalTech/PM6125 family and many matching patch numbers; topaz GPU presenter/modes, direct MDP scanout and real battery/charger patches are reference candidates | `MakrSas/ios-topaz` at `e4772911e116ab4ab6c4ac1f38e6106fefe8b483` (public repo; comparison only) |
| Redmi Pad SE, Lenovo Xiaoxin Pad 2022 | nothing recorded | — | `losthappines/UniXNU-xun`, `xVanTuring/UniXNU-tb128fu` (UniXNU) |

## Same GPU — Adreno 610 (family Adreno 6xx; open driver freedreno / Turnip / msm)

Other Adreno 610 phones (Snapdragon 662/665/460: `poco-m3`, `moto-g-30`, `moto-g-9-play`, `nokia-5-3`,
`galaxy-tab-a7-10-4`, `moto-g-play-2021`): only POCO M3 has progress (boot, keyboard, stability; gles/gpu
in-progress; metal broken → `denis0001-dev/hackios-xnu-citrus`), moto g30 has gles/gpu in-progress
(`hectorpro587/darwin-caprip`). No Adreno 610 phone has Metal marked `works`; **GLES is the proven path**
on this GPU.

Where Metal works on Adreno 6xx (read for the A6xx Metal path):
- Pixel 4a (Adreno 618, HAKIOS_METAL_CHIP): `lopro104/hakios_device_google_sunfish` README — native Metal via HakiOS Metal plug-in.
- Pixel 3 / Pixel 5 (A630/A620): `andyleenz/pixel3-ios`, `DenialOfGravity/ios-redfin` — HakiOS Metal driver, BlueMetal/AdrenoMetal → metal2vulkan → Turnip; Venus hardware H.264/HEVC VideoToolbox encoder (video-encode works!).
- POCO X5 Pro (A642L): `oosexgang/hakios-xnu-kernel` `docs/reference/metal.md` — hakios-metal on Adreno, 110–118 fps swipes.
- `NWylynko/ios-flame` (Metal frontend), `steelbrain/metal2vulkan` (Metal→Vulkan), Mesa Turnip `TU_DEBUG=noconform`.

Known GPU issues to avoid re-debugging (tracker `gpu-issues`):
- **white-widgets**: HEIC widget snapshots need VideoToolbox hardware HEVC; fix = Apple's
  `AppleVideoToolboxParavirtualizationDriver` backed by Android MediaCodec, oneios-encoder
  (`akshaynexus/OneiOS` `kernel/patches/oneios-hosted/codec/README.md`); iOS 27 needs tile session
  (`ests`, `epti`, `etil`, `ecti`). On spes the same missing HW encoder crashes mediaserverd for
  video playback → record under **video-encode** when worked on.
- **black-ui**: Metal path failing draws black; keep widgets/WidgetRenderer on the CPU/GLES path until
  Metal covers them (e.g. POCO X3 Pro removed `WidgetRenderer_Default` from `mtl2-clients`; Pixel 4
  keeps widgets on the CPU path). Earth/live wallpapers need Metal → already noted on spes.
- **gpu-fault / out-of-memory**: recover and log the fault instead of hanging (Tab S7+ port); heavy
  wallpapers can exhaust GPU memory on 4 GB phones (ios-rain split pool 448+384 MB; spes has 6 GB but the
  iOS pool is still bounded).
- **glitches/slow**: spes NOTES — 0168 pitch rounding was reverted (sheared rows); 0169 cached-PTE
  experiment; per-submission cache maintenance is the bottleneck.

## Tracking gaps on spes right now

- Battery/charging: placeholder SweetBattery; ios-rain has real gauge + charger code for the same SoC (different board part — read for the pattern).
- Vibration: probe only (ios-spes 0114); ios-rain 0991 GPIO 36.
- Bluetooth: not started anywhere on SM6225; WCN3990 BT is the same combo chip as Wi-Fi.
- Cellular/modem data: not started; `hakios-device-sapphiren` has MPSS/QRTR diagnostics only.
- Camera: not started.
- Video encode (white widgets / YouTube): no hardware encoder service on spes yet; OneiOS oneencoder/MediaCodec approach.
- USB live log: USB driver disabled on spes → `sweetusb=2` cannot stream yet; iOSPlus10 bootlog/panic-over-USB (0360/0367) + op10tool are the model to port once USB PHY is up.
