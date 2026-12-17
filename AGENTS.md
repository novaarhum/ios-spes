# Working on ios-sweet

- Read `NOTES.md` before starting; it contains the project goal, hardware facts,
  current blocker, local artifact locations and the next concrete action.
- The user switches agents frequently. Update the active handoff in `NOTES.md`
  after each milestone and before stopping. Record commits, CI run IDs, exact
  build/boot results and unfinished work. Distinguish observations from guesses.
- Commit completed changes. Use `gh` for GitHub Actions kernel builds and logs.
  Local single-file cross-compiles are useful before spending a CI run.
- Device bring-up uses temporary `fastboot boot` images. Preserve the Android
  installation and partition backups. The user approved (2026-10-15) using
  internal UFS for iOS and said Android may be deleted: the iOS root goes
  into the existing `userdata` partition (no GPT changes). Keep bootloaders,
  recovery, modem, persist and the backups intact, and confirm each
  destructive step with the user before running it.
- Keep device dumps, serial numbers and downloaded Apple artifacts out of git.

## Language and crate-import rule

- **Rust first**: tools, loaders, UEFI apps (`uefi` crate), host/flashing tools, services and driver
  logic behind a thin C/C++ shim are written in Rust.
- **Import before writing**: use popular crates.io libraries for standard formats and protocols
  (`uefi`, `android-sparse`, `lzfse_rust`, `lzma-rs`, `flate2`, `zip`, `plist`, `simple_asn1`,
  `object`, `goblin`, `gimli`, `addr2line`, `macos-unifiedlogs`, `ureq`, `clap`, …), and import
  akshaynexus/OneiOS crates as Cargo git dependencies pinned by `rev`
  (`oneios-image`, `oneios-imagebuild`, `oneios-tweaks`, `oneios-ios`, `oneios-sym`, `oneios-ksym`,
  `oneios-log`, `oneios-ioslog`, `oneios-a64`, `oneios-prelink`, `oneios-kernel`, `oneios-phone`,
  `oneios-package`, `oneios-serve`, `oneios-conf`, `oneios-json`, `oneios-common`; runtime: `xh-core`,
  `xnuhost-abi`, `xnuloader`, `onebridges`, `onecamera`, `oneencoder`, `oneios-display`,
  `oneios-switches`, `xnuhost`, `oneios-gunyah`, `drm2kgsl-sys`) instead of rewriting logic that
  already exists (both MIT; credit and keep licences).
- **Install, don't reimplement CLIs**: `cargo install --git https://github.com/akshaynexus/iOSPlus10
  op10tool` and `cargo install --git https://github.com/akshaynexus/OneiOS oneios-tool`; this port's
  single debug entry point is `tools/spesctl` (`spesctl boot-log|panic|log --follow|ctl|phone`),
  which wraps those two CLIs.
- **C/C++ only** where Rust cannot go: XNU itself, IOKit C++ interfaces, patches to existing
  C/C++ code, vendor ABIs, and thin shims. **No Python in anything that ships or runs on the
  device**; Python is fine for small dev scripts (existing `tools/*.py`).

## iOSOnAnd tracker

This port's per-phone status is on the iOSOnAnd tracker (http://hackios.appaiproxy.com/device/redmi-note-11),
repo OWNER/REPO (the maintainer's fork of `AdyaGMD/ios-spes`), phone `redmi-note-11`.
Follow the `iosonand-tracker` skill (`.claude/skills/iosonand-tracker/SKILL.md`; latest at
http://hackios.appaiproxy.com/SKILL.md):
- keep `cli.mjs` outside the repo (`~/.local/share/iosonand/cli.mjs`) and read/verify its sha256
  before running (sha256 as fetched 2026-12-17: `b8cc15d64d948d71197ed8754a5a75d3d0d7e00f6b842e9cbc4dcaa97f7a3841`);
- ask the user once how tracker updates and release posts should go (`auto`, `ask`, `off` in
  `~/.config/iosonand/agent-prefs.json`) and update after a phone boot or release as they chose;
- always ask and show the file and caption before uploading any image or video (`--photo`,
  `media-upload`, `update` with files), even when updates are set to `auto`;
- never include personal data, vendor files or keys, and only claim what a log, capture or pushed
  doc shows — anything unproven stays `unknown`; a `--source` is always a public commit/log/doc link;
- `TRACKER_TOKEN` / the CLI's saved login stays out of tracked files; `.env`, `.env.*`, `cli.mjs`
  and `TRACKER_QUEUE.md` are gitignored.
- Use the tracker CLI for research (`references`, `porting`, `components`, `status-get`,
  `gpu-issues`) and for updates (`status-set`, `feature-add`, `gpu-set`, `gpu-issue-add`,
  `gpu-issue-set`, `repo-add`, `repo-lineage`).
