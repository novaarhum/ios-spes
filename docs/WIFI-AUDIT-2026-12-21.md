# Spes modem/Wi-Fi bring-up audit — 2026-12-21

Scope: read-only audit of `xnu/patches/0099-spes-modem-wifi.patch` (SpesModem.cpp,
applies as `iokit/Kernel/arm/SpesModem.cpp`) against `docs/SPES-AUDIO-WIFI.md`, the
live FDT (`dtb/spes-live.dtb`) and ios-rain patches 1047–1053
(`references/ios-rain/xnu/patches/`). No kernel or boot-arg change was made by this
audit, and no hardware boot was performed.

## Hardware facts confirmed against the live FDT / docs

- Apps SMMU: `qcom,icnss` uses SMMU SID `0x1a0`, mask 1. 0099 `WLAN_SID 0x1A0`,
  `WLAN_SID_MASK 0x1` — matches.
- WLAN MSA: DT `wlan_msa_region` `0x51900000 + 0x100000` (inside PIL Reserved).
  0099 `WLFW_MSA_BASE 0x51900000`, `WLFW_MSA_SIZE 0x100000` — matches.
- Supplies listed by stock evidence (`docs/SPES-AUDIO-WIFI.md`): RPM L17 (1.3rfa),
  L16 (1.8xo), L23 (3.3ch0), L8 (cxmx).
- `docs/SPES-UPSTREAM-20261021.md`: upstream allocates a 16 MiB DMA pool at
  `0xe0000000`, inside spes DRAM and outside the XNU high memory bank and the explicit
  reserved ranges. 0099 uses `MODEM_POOL_BASE 0xE0000000`, `MODEM_POOL_SIZE 0x01000000`.

## 0099 DMA ownership (as written)

- `pool_alloc()` hands out 4 KiB-aligned slices of the fixed `0xE0000000..0xE1000000`
  pool. The pool is mapped once through `IOMemoryDescriptor::map(kIOMapWriteCombineCache)`
  (Normal non-cacheable, so no CPU cache maintenance is required on either side).
  Every address programmed into WLAN hardware/firmware is the physical address from
  `pool_alloc` (CE source/dest rings, RX/TX buffers, WMI/HTT ring and buffers, rmtfs,
  SCM args) or a physical carveout address (`WLFW_MSA_BASE`). There is no separate
  IOVA/DMA-map layer.
- `smmu_identity()` installs one extra context bank clone on the apps SMMU for SID
  `0x1a0`: S2CR type 0 (translate), SMR valid, `SCTLR.M=0` (stage 1 off), all stage-1
  tables/MAIR cleared, CB index >= 4 (keeps clear of the loader's CB0–3), SMR/S2CR
  read back and validated before use. That makes the WLAN master's addresses pass
  through unchanged — consistent with the physical-address-only pool above.
- The modem/wifi thread runs only when boot-arg `modem=1`; WLAN SID is installed only
  when `wifi=1`. If no SMMU stream can be installed, `wifi_on` is forced to 0 and the
  radio stays off.
- Firmware is read read-only from `modem_a` (`sweet_ufs_read_part`), with a CRC32
  table pinning the expected HyperOS 2.0.208 NON-HLOS files; the PIL carveout is
  mapped only while copying segments and `auth_and_reset` locks it; no EFS writes;
  polling only, no interrupts.
- The fastmap IOVA pool (`0xa0000000 + 0x10000000` in the DT) is not used. That is
  fine for the current design (all buffers are physical addresses in the dedicated
  pool), but it means the identity CB gives **no SMMU isolation** of the WLAN master
  during bring-up. Acceptable as a diagnostic step; it should not be described as a
  proper IOMMU-backed mapping.

## Gaps found against ios-rain 1047–1053 (same WCN supply family)

ios-rain's final effective Wi-Fi recipe after their M1–M7 tests is:

1. **1049 (kept): vote the four WCSS rails on through RPM before `modem_boot` when
   `wifi=1`** — L8A 640 mV, L16A 1.8 V, L17A 1.304 V, L23A 3.0 V, 100 mA, `swen=1`,
   both active and sleep RPM sets, then ~10 ms settle. Without them WLFW `cap`
   failed with err 119 forever on a cold/brown-out chip.
2. **1051 (partly kept): power-cycle the rails** — vote `swen=0` on those rails for
   100 ms before voting them on, because a warm reboot leaves the WCN/MSA in the last
   session's state and `cap` fails with err 119 until a full power-off.
3. **1052 (kept): do NOT enable RF_CLK1/RF_CLK2** (RPM `clka` ids 4/5) — with them on
   the radio answered `cap` but heard 0 beacons in 9 scans (deaf radio). Keep L23A at
   3.0 V, not 3.312 V. Explicitly vote them off in case RPM kept an earlier vote.
4. **1053 (fix for 1051): do NOT zero the MSA from the CPU** — the 1 MiB MSA sits in
   PIL Reserved; stores to it stalled the modem thread for good and the modem never
   booted. Only the 100 ms rails-off remains.
5. **1047 (optional, later): prefer a usable 5 GHz BSS** when joining (score +15 dB
   for >4900 MHz with RSSI >= -75 dBm), because band-steering APs kick 2.4 GHz clients
   after 2–4 min and our join does not follow 802.11v transition requests.
6. **1048**: unrelated (Safari container ENOENT), not a Wi-Fi patch.

What 0099 has today: **none of the rail voting/power-cycle**, and therefore none of
the 1052/1053 pitfalls either (no CPU writes to MSA, no RF_CLK votes). `grep` over
0099 confirms there is no `ldoa`/`clka`/`rpm_write` usage at all.

Available infrastructure for a follow-up patch: `spes_rpm_kvp(set, type, id, key, value)`
already exists (patch 0142, shared with the GPU clock/DDR vote and codec L14), logs
`SPES RPM: request set %u %#x/%u %#x=%u: acked` and returns 0 on ack. RPM type strings
are big-endian fourcc (`"ldoa"` 0x616F646C, `"clka"` 0x616B6C63, keys `"uv"` 0x7675,
`"ma"` 0x616D, `"swen"` 0x6E657773, `"pccb"` 0x62636370). The link only exists when
the GPU probe opened `rpm_requests` (all UI boot images pass `spesgpu=1
spesgpuprobe=1`; `spesgpuprobe` gating should be checked before relying on it).

## What this means for the next diagnostic boot

- hw3 booted without `modem=1 wifi=1` (only the builder's `SWEET_EXTRA_ARGS` adds
  them), so the log has no WLFW traffic: `marconi-wifi -> none`, no association
  lines. That boot says nothing about whether 0099 works.
- First diagnostic boot should include `modem=1 wifi=1` and look for, in order:
  `smmu: WLAN identity ... -> OK`, `SMEM apps<->modem partition`, `PAS id 4
  supported`, modem segments loaded / `auth_and_reset`, `SMP2P slave-kernel READY`,
  GLINK/QRTR service discovery, `wlfw: ...`, `cap`, BDF/cal report, `FW_READY`,
  WMI service ready, scan results (SSID/BSSID masked).
- If `cap` fails with err 119 (or firmware restarts forever), the ios-rain 1049 +
  1051 + 1052 recipe is the next change: rails off 100 ms, vote the four LDOs on
  (3.0 V on L23A), force RF_CLK1/2 off, **no MSA zeroing**. If the RPM link is not
  up in that boot, start the GPU RPM probe first or add an explicit RPM link open
  wait to the modem thread.
- After bring-up works, consider 1047's 5 GHz join preference and the IOVA/isolation
  question, in that order.
