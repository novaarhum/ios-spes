# Reference repos and docs (pinned 2026-12-17)

Base repo is this directory (`AdyaGMD/ios-spes`, branch `spes` @ `bdc2682e…`), remote `upstream`.
Cloned reference repos live side by side in `references/` (gitignored); large ones are listed only.

## Base

| Repo | Branch | Commit | Role |
| --- | --- | --- | --- |
| `AdyaGMD/ios-spes` | `spes` | `bdc2682efd6398f61185eab398361b066bf93794` | **fork base** — Redmi Note 11 port (ios-sweet/topaz fork), iOS 16.7.16, 169 patches, GLES works, Metal opt-in |

## Cloned in `references/`

| Repo | Branch | Commit | Why |
| --- | --- | --- | --- |
| `dipa-studio/ios-sweet` | `main` | `45263bee51df4a0f55cdf9c649af886399488ddb` | root project: XNU + iOS 16.7.16 iPhone X, shim, sweetusb live log (0072–0077), sweetlog ring (0047) |
| `MakrSas/ios-topaz` | `topaz` | `e4772911e116ab4ab6c4ac1f38e6106fefe8b483` | direct parent: SM6225 khaje boot shim, FT5452 touch, Wi-Fi, battery, docs |
| `taynotfound/ios-rain` | `rain` | `95dc4cba9df5fc5e94fa9bc0c841a187c4b3af54` | Redmi 10C (SM6225): 36–49 fps GLES, GPU pool split, USB live log `sweetusb=2/3`, battery/charging, vibration, RTC, video fix (patches 0960+) |
| `DEV-AdriBOT/hakios-device-sapphiren` | `main` | `71fea187d748f6ecb401683402bfafd122ca90f0` | Redmi Note 13 4G HakiOS Khaje layer (A610 no GMU, ARMv8.0, WCN3990 survey) |
| `NWylynko/ios-flame` | `main` | `745c4341af86089efb0df851fa8a27fb8face624` | Metal frontend used by the opt-in Metal path |

## Listed only (large / install via cargo or fetch raw)

| Repo | Branch | Commit | Why |
| --- | --- | --- | --- |
| `oosexgang/hakios-xnu-kernel` | `common` | `e0a081abc507a8856b09576efbfb901dfc7497de` | HackiOS: EAGL bridge, RedwoodGPU, RedwoodAudio, `docs/reference/metal.md` |
| `MsD0S2000/hakios-spesnel` | `common` | `e43c218fbc1ed9997929824fb933fb75096d5e55` | HakiOS iOS 27.2 / xnu-12377 build for spesn (`docs/PORTING-spesn.md`); not booted yet |
| `akshaynexus/iOSPlus10` | `main` | `146e889430bab755329dde7104cc0fa002f44bfb` | NegroniMetal, bootlog/panic-over-USB patches (0360/0367), `op10tool` CLI (cargo install --git) |
| `akshaynexus/OneiOS` | `main` | `ac56e3b45cfc7aa233910d8796a25475b798a13a` | `oneios-tool` CLI + crates (oneios-image, oneios-phone, oneios-encoder, …), codec/README.md (white widgets / HW HEVC) |
| `Project-Silicium/Mu-Silicium` | `main` | `08427148f2f344615b0106922aefdfaea6f1269c` | WoA UEFI: `spes` listed **Inactive** (v3.5 Status.md: USB device mode ❌), USB host/display/storage ✅ |
| `MakrSas/topaz-woa` | `main` | `bfe5c15fd63e0038826d84dcbd2a1ff814d52654` | Windows on ARM for topaz (same SM6225): UEFI patches, DWM on A610 |
| `Angelpro09xd/hakios-xnu-kernel` | `main` | (same README as oosexgang fork) | HakiOS registry source for sapphire |
| `steelbrain/metal2vulkan` | — | — | Metal→Vulkan translation used with Turnip |

## Debug docs read (raw, in `docs/research/debug-refs/` not committed — links only)

- iOSPlus10: `patches/xnu/README-bootlog.md`, `0367-negroni-bootlog.patch`, `README-panic.md`,
  `0360-negroni-panic-usb.patch`, `README-usb.md`; `scripts/debug/usblog.sh`; `docs/usb-network.md`.
- OneiOS: `tools/oneios-tool/README.md`, `kernel/patches/oneios-hosted/README.md`,
  `kernel/patches/oneios-hosted/codec/README.md`, `docs/booter.md`, `tools/oneios-gui/README.md`.

## Tracker queries used

`check`, `catalog spes`, `status-get --device redmi-note-11`, `references --device redmi-note-11`,
`references --chip SM6225`, `--chip "Snapdragon 680"`, `--gpu "Adreno 610"`, `--area metal`,
`--area gles`, `--area audio`, `--area wifi`, `--area touch`, `--area video-encode`,
`porting --codename spes` (no records), `components`, `gpu-issues --kind white-widgets`,
`gpu-issues --kind black-ui`, `status-get` for `redmi-note-13-4g`, `redmi-10c`,
`redmi-note-12-4g`, `fiio-jm21`, `fork-list --device redmi-note-11`.
