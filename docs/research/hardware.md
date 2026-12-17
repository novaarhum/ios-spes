# Redmi Note 11 (`spes`) hardware sheet

Read from the connected phone with `adb shell getprop` / `dumpsys` on 2026-12-17 (Android 16,
build `BP2A.250805.005`), cross-checked with the device trees/kernels named below. Anything not
confirmed on the phone is marked *(source)*.

| Item | Value | Where seen |
| --- | --- | --- |
| Brand / model | Xiaomi Redmi Note 11, model **2201117TG** | `ro.product.manufacturer`, `ro.product.model` |
| Codename | **spes** (siblings: `spesn` NFC; board `bengal`, hardware sku `k7t`) | `ro.product.device`, `ro.product.board`, `ro.boot.product.hardware.sku` |
| SoC | Qualcomm **SM6225 "khaje"**, marketing **Snapdragon 680 4G** (part no. SM6225-xx, board `KHAJE`) | `ro.soc.model`, `/proc/cpuinfo` Hardware |
| CPU | 8 cores, ARMv8.0-A: 4× Cortex-A73 "Gold" (MIDR `0x41d09`, ~2.4 GHz) + 4× Cortex-A53 "Silver" (MIDR `0x51d801`, ~1.9 GHz), Kryo 265 branding | `/proc/cpuinfo` CPU part (`0xd09` ×4, `0x801` ×4); ios-spes README |
| ISA notes | ARMv8.0 only: no LSE atomics, no RCpc/`ldapr`, no PAN. Silver cores have no 16K page granule → XNU runs on the 4 Gold cores (`cpus=4`) | ios-topaz README, ios-spes patch 0081/0082 |
| GPU | **Adreno 610** (A6xx family, **no GMU**), kernel driver `kgsl-3d`, 128 KB GMEM, 600–785 MHz (GPLL0; 1115 MHz tested, no gain) | `dumpsys SurfaceFlinger` "Adreno (TM) 610, OpenGL ES 3.2 V@0757.0"; ios-spes NOTES |
| Open GPU driver | Mesa **freedreno** (GLES) and **Turnip** (Vulkan) in the `msm` DRM family; no GMU → kernel GPU service (RedwoodGPU-style) votes the clock over GPLL0 | tracker: `freedreno / Turnip (msm)` |
| RAM | 6 GB LPDDR4X (kernel sees 5 788 236 kB; +2 GB "memory extension" is swap and not RAM) | `/proc/meminfo` MemTotal |
| Storage | **UFS** on `4804000.ufshc` (`ufshcd-qcom`), ~128 GB SKU (Android `/data` 102 GB extents), `/dev/block/by-name/userdata` on UFS LUN; `4 194 304 × 4 KiB` `userdata` holds the iOS HFS+ root | `ls /sys/bus/platform/drivers`, ios-spes/shim |
| Display panel | 6.4" AMOLED 1080×2400, 90 Hz capable, 420 dpi, DSI panel `qcom,mdss_dsi_panel_k7_38_0c_0b_fhdp_video` (live `androidboot.lcmtype=dsi_panel_c3q_45_02_0c_fhdp_video_display`), splash framebuffer at `0x5c000000`; 90 Hz breaks drawing/touch → run 60 Hz | `wm size`, `dumpsys display`, ios-spes PORTING notes |
| Touch | **FocalTech** (FT5452/FT3418 class) at I²C `0x38` (`1-0038`), AVDD on GPIO98 (SOUTH tile), reset GPIO86, IRQ 80, 1080×2400 integer coordinates; report id `54:52` | `ls /sys/bus/i2c/devices`, ios-spes patch 0088/0093 |
| Buttons | PMIC keys (power, volume up/down) via PM6125; patched opt-in `sweetkeys=1` | ios-spes patch 0096 |
| PMIC | Qualcomm **PM6125** (+ PMI632-class sub-PMIC; SMB charger) | ios-spes PORTING, mainline pmaports `linux-xiaomi-spes` |
| Wi-Fi / Bluetooth | **WCN3990** (legacy WLAN firmware in the modem protection domain, platform driver `icnss`); booted via TrustZone PAS + GLINK/QRTR + WLFW (`modem=1 wifi=1`); Bluetooth is on the same combo chip over UART/HS — **not started** | `drivers/icnss`, ios-spes patches 0099/0110/0113, hakios-device-sapphiren README |
| Modem | Qualcomm MPSS in `modem_a`, QRTR/QMI over GLINK; **no cellular data/calls yet** | ios-spes README, tracker |
| Audio | **WCD937x** codec (`wcd937x_codec`, `swr-wcd` SoundWire) + 2× **aw87559** speaker amps (I²C); ADSP firmware + APR; speaker output works via HackiOS RedwoodAudio HAL (+ `spesvol` limiter), mic untested, headphones untested | `ls /sys/bus/platform/drivers`, ios-spes patches 0115/0117/0142-0153 |
| Camera / vibration / sensors | Not started; vibrator probed only (patch 0114) | ios-spes README |
| USB | Synopsys Femto USB2 PHY (device mode); **kernel USB driver disabled on spes** in ios-spes → no USB live log yet; USB Ethernet live log is the iOSPlus10/ios-sweet design (`sweetusb=2`, CDC-ECM 1209:0001, host 192.168.7.1, console UDP 5140) | ios-spes README, ios-sweet tools/sweet-usbnet.sh |
| Bootloader | **Locked** today: `ro.boot.flash.locked=1`, `ro.boot.verifiedbootstate=green`, `ro.boot.vbmeta.device_state=locked`, active slot `_a`. Xiaomi unlock through Mi Unlock (account binding + waiting period) required before any `fastboot boot`; unlocking wipes data | adb `getprop` |
| Boot image format | boot/vendor_boot header **v3** on OS1.0.8.0 firmware, shim accepts v3 and v4; `fastboot boot` of `shim-boot.img`, nothing flashed to boot partitions; iOS root goes into `userdata` (**wipes Android data**) | ios-spes README, postmarketOS deviceinfo (`header_version=3`) |
| Mu-Silicium (WoA UEFI) | **Exists but inactive**: Project-Silicium Mu-Silicium Status.md v3.5 lists *Xiaomi Redmi Note 11 `spes`*, state **Inactive**: Display / Internal Storage / Side buttons / USB host / SD / Windows boot / Linux boot ✅; **USB device mode ❌** (so no fastboot-over-UEFI / mass storage). Same SoC `topaz` has an active WoA port (`MakrSas/topaz-woa`, UEFI from RAM via `fastboot boot`, DWM on Adreno 610). Mainline Linux: postmarketOS `device-xiaomi-spes` (downstream 4.19), plus mainline SM6225 work on sibling boards | Project-Silicium Status.md, MakrSas/topaz-woa, postmarketOS pmaports |

## Sources for the board facts

- Device's own `spes` bring-up: `AdyaGMD/ios-spes` (README, docs/TOPAZ-UPSTREAM.md, patches 0088–0167).
- `Jabiyeff/kernel_xiaomi_sm6225` at `6c2b3e7`: `arch/arm64/boot/dts/vendor/qcom/{khaje,khaje-idp,spes}.dtsi`,
  `pinctrl-khaje.c`, `focaltech_core.c` (cited by ios-spes).
- `postmarketOS/pmaports` `device/testing/device-xiaomi-spes` (downstream kernel `muralivijay/kernel_xiaomi_sm6225`).
- `MsD0S2000/hakios-spesnel` `docs/PORTING-spesn.md` (live FDT derived values, UFS `4804000.ufshc`, panel, touch, PMIC).
- `DEV-AdriBOT/hakios-device-sapphiren` README (Khaje/SM6225 HakiOS notes: no GMU at A610, Femto USB2 PHY, WCN3990 WLFW/MSA limits).
- `MakrSas/ios-topaz` README (SoC memory map: GIC `0xf200000`/`0xf300000`, UFS `0x4804000`, splash `0x5c000000`, PS_HOLD `0x440b000`, IMEM `0xc12565c`, TLMM tiles WEST `0x500000` / SOUTH `0x900000` / EAST `0xd00000`).

## Warnings from the hardware

- The bootloader is **locked** — nothing can be booted or flashed until Mi Unlock completes.
- The iOS root lives in `userdata`: installing it **erases Android's user data**; boot/vendor_boot/modem/persist are never written.
- 90 Hz must stay off until the panel path is fixed; use 60 Hz.
- 6 GB RAM: the GPU pool is limited (see ios-rain's 832 MB split pool workaround for 4 GB phones, patches 1036); heavy wallpapers can exhaust GPU memory.
