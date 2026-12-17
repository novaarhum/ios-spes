//! spesctl — one debug entry point for the Redmi Note 11 (`spes`) iOS port.
//!
//! It does not reimplement the existing tooling. Every command calls one of the two
//! upstream CLIs (both MIT) and forwards its output and exit status:
//!
//! * `op10tool`   — akshaynexus/iOSPlus10: native (fastboot-boot) ports. USB CDC-ECM
//!                  console, command server on UDP 5141, boot log decode/panic capture.
//! * `oneios-tool` — akshaynexus/OneiOS: hosted (adb, OneOS on One UI) ports: phone
//!                  staging, `phone log --follow`, `phone ioslog`, panic and symbol tools.
//!
//! Install them with Cargo:
//!   cargo install --git https://github.com/akshaynexus/iOSPlus10 op10tool
//!   cargo install --git https://github.com/akshaynexus/OneiOS oneios-tool
//!
//! The port boots natively (`fastboot boot` of the ios-sweet shim, AdyaGMD/ios-spes),
//! so the native backend is the default; `--backend hosted` switches to the adb path
//! used by a port that runs under Android.

use clap::{Parser, Subcommand, ValueEnum};
use std::io::Write;
use std::net::UdpSocket;
use std::path::PathBuf;
use std::process::{Command, ExitCode, Stdio};
use std::time::Duration;

const CONSOLE_RING: usize = 64 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
enum Backend {
    /// Pick from the phone: adb device present -> hosted, otherwise native.
    Auto,
    /// Native fastboot boot (ios-sweet shim / UEFI): op10tool over USB.
    Native,
    /// Hosted under Android (OneOS / OneiOS): oneios-tool over adb.
    Hosted,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
enum ToolName {
    Op10tool,
    OneiosTool,
}

#[derive(Parser, Debug)]
#[command(
    name = "spesctl",
    version,
    about = "One debug entry point for the Redmi Note 11 (spes) iOS port",
    long_about = "Wraps op10tool (akshaynexus/iOSPlus10, native USB boot) and oneios-tool \
                  (akshaynexus/OneiOS, adb/hosted boot) behind one command.\n\n\
                  Typical native flow (this port):\n  \
                    spesctl boot-log              decode the last boot's console\n  \
                    spesctl log --follow          live console over USB (op10tool ctl log)\n  \
                    spesctl panic                 last panic from the live log\n  \
                    spesctl ctl ping              USB command server (UDP 5141)\n\n\
                  Hosted flow (OneOS on One UI, adb):\n  \
                    spesctl --backend hosted log --follow\n  \
                    spesctl --backend hosted boot-log\n  \
                    spesctl phone stage image DIR"
)]
struct Cli {
    /// Which boot path to talk to.
    #[arg(long, global = true, value_enum, default_value_t = Backend::Auto, env = "SPESCTL_BACKEND")]
    backend: Backend,

    /// Path to the op10tool binary.
    #[arg(long, global = true, env = "OP10TOOL", default_value = "op10tool")]
    op10tool: String,

    /// Path to the oneios-tool binary.
    #[arg(long, global = true, env = "ONEIOS_TOOL", default_value = "oneios-tool")]
    oneios_tool: String,

    /// Path to adb (used only by --backend auto to detect a booted Android phone).
    #[arg(long, global = true, env = "ADB", default_value = "adb")]
    adb: String,

    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand, Debug)]
enum Cmd {
    /// Capture and decode the boot log (USB boot log on native, xnuhost.log on hosted).
    BootLog {
        /// Write the decoded log to this file instead of stdout.
        #[arg(long)]
        file: Option<PathBuf>,
        /// How many previous boots / lines to show.
        #[arg(long)]
        slots: Option<String>,
    },
    /// Fetch the last panic (from the live USB log on native, xnuhost.log on hosted).
    Panic {
        /// Optional file to save the panic text to.
        #[arg(long)]
        file: Option<PathBuf>,
    },
    /// Live console: UDP 5140 over USB on a native boot, adb xnuhost.log/dmesg on hosted.
    Log {
        /// Keep following (native: poll op10tool ctl log for new bytes; hosted: oneios-tool --follow).
        #[arg(long)]
        follow: bool,
        /// Hosted: named log (xnuhost, switch, return, outcome, display, bootui, watchdog, usb, ioslog).
        #[arg(long)]
        file: Option<String>,
        /// Hosted: lines to show.
        #[arg(long)]
        tail: Option<String>,
        /// Save the captured stream to this file.
        #[arg(long)]
        save: Option<PathBuf>,
        /// Hosted: list the logs on the phone.
        #[arg(long)]
        list: bool,
        /// Extra arguments passed straight to the wrapped tool.
        #[arg(last = true)]
        extra: Vec<String>,
    },
    /// USB command server (native only): forwarded to `op10tool ctl ARGS...`.
    Ctl {
        /// Command and arguments for the phone's control server (ping, log, bootlog, settime, reboot, ...).
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// Stage and check images over adb: forwarded to `oneios-tool phone ARGS...`.
    Phone {
        /// Arguments for `oneios-tool phone` (stage, log, ioslog, status, ...).
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// Pass straight through to either wrapped CLI (no changes).
    Tool {
        #[arg(value_enum)]
        which: ToolName,
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// Print which backend was detected and which wrapped binaries are installed.
    Doctor,
}

struct Ctx {
    op10tool: String,
    oneios_tool: String,
    adb: String,
    backend: Backend,
}

impl Ctx {
    fn resolved(&self) -> Result<Backend, String> {
        match self.backend {
            Backend::Auto => {
                let adb_ok = Command::new(&self.adb)
                    .args(["get-state"])
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status()
                    .map(|s| s.success())
                    .unwrap_or(false);
                Ok(if adb_ok { Backend::Hosted } else { Backend::Native })
            }
            b => Ok(b),
        }
    }
}

fn run_status(mut cmd: Command) -> ExitCode {
    match cmd.status() {
        Ok(s) => ExitCode::from(s.code().unwrap_or(1) as u8),
        Err(e) => {
            eprintln!("error: cannot run {:?}: {e}", cmd.get_program());
            ExitCode::from(127)
        }
    }
}

fn op10tool(ctx: &Ctx, args: &[&str]) -> Command {
    let mut c = Command::new(&ctx.op10tool);
    c.args(args);
    c
}

fn oneios(ctx: &Ctx, args: &[String]) -> Command {
    let mut c = Command::new(&ctx.oneios_tool);
    c.args(args);
    c
}

fn cmd_boot_log(ctx: &Ctx, backend: Backend, file: Option<PathBuf>, slots: Option<String>) -> Result<ExitCode, String> {
    match backend {
        Backend::Native => {
            let mut args: Vec<String> = vec!["bootlog".into()];
            if let Some(n) = slots {
                args.push(n);
            }
            if let Some(f) = file {
                args.push("--file".into());
                args.push(f.to_string_lossy().into_owned());
            }
            let refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
            Ok(run_status(op10tool(ctx, &refs)))
        }
        Backend::Hosted => {
            let mut args: Vec<String> = vec!["phone".into(), "log".into(), "--file".into(), "xnuhost".into()];
            if let Some(t) = slots {
                args.push("--tail".into());
                args.push(t);
            } else {
                args.push("--tail".into());
                args.push("200".into());
            }
            if let Some(f) = file {
                args.push("--save".into());
                args.push(f.to_string_lossy().into_owned());
            }
            Ok(run_status(oneios(ctx, &args)))
        }
        Backend::Auto => unreachable!("resolved first"),
    }
}

fn cmd_panic(ctx: &Ctx, backend: Backend, file: Option<PathBuf>) -> Result<ExitCode, String> {
    match backend {
        Backend::Native => {
            // The USB command server keeps answering after a panic (iOSPlus10 0360):
            // `ctl log` resends the last 64 KiB of the console ring, which holds the panic.
            let out = op10tool(ctx, &["ctl", "log"]).output().map_err(|e| {
                format!(
                    "cannot run {} ctl log: {e}\n  install: cargo install --git https://github.com/akshaynexus/iOSPlus10 op10tool",
                    ctx.op10tool
                )
            })?;
            let text = String::from_utf8_lossy(&out.stdout);
            let start = text
                .find("panic(cpu")
                .or_else(|| text.find("Debugger message: panic"))
                .or_else(|| text.find("panic("))
                .unwrap_or(0);
            let panic = &text[start..];
            if start == 0 && !text.contains("panic") {
                eprintln!("spesctl: no panic line in the live console ring (normal boot, or the log was not captured)");
            }
            if let Some(f) = file {
                std::fs::write(&f, panic).map_err(|e| format!("write {}: {e}", f.display()))?;
                println!("saved panic text to {}", f.display());
            } else {
                print!("{panic}");
            }
            Ok(ExitCode::SUCCESS)
        }
        Backend::Hosted => {
            let mut args: Vec<String> = vec![
                "phone".into(),
                "log".into(),
                "--file".into(),
                "xnuhost".into(),
                "--filters".into(),
                "panic".into(),
                "--tail".into(),
                "400".into(),
            ];
            if let Some(f) = file {
                args.push("--save".into());
                args.push(f.to_string_lossy().into_owned());
            }
            Ok(run_status(oneios(ctx, &args)))
        }
        Backend::Auto => unreachable!("resolved first"),
    }
}

/// Print only the bytes of `now` that were not in `seen` (the kernel ring is 64 KiB and
/// `op10tool ctl log` resends the whole ring every time).
fn print_delta(seen: &mut Vec<u8>, now: &[u8], out: &mut dyn Write, save: &mut Option<std::fs::File>) {
    let tail: &[u8] = if now.len() > CONSOLE_RING { &now[now.len() - CONSOLE_RING..] } else { now };
    if seen.is_empty() {
        let _ = out.write_all(tail);
        if let Some(f) = save.as_mut() {
            let _ = f.write_all(tail);
        }
        *seen = tail.to_vec();
        return;
    }
    // New bytes either extend the old buffer or wrap around inside the ring.
    let overlap = seen
        .iter()
        .zip(tail.iter())
        .take_while(|(a, b)| a == b)
        .count();
    if overlap == tail.len() && tail.len() >= seen.len() {
        let new = &tail[seen.len()..];
        let _ = out.write_all(new);
        if let Some(f) = save.as_mut() {
            let _ = f.write_all(new);
        }
    } else if overlap == tail.len() {
        // nothing new
    } else {
        let _ = out.write_all(tail);
        if let Some(f) = save.as_mut() {
            let _ = f.write_all(tail);
        }
    }
    *seen = tail.to_vec();
    let _ = out.flush();
}

fn cmd_log(
    ctx: &Ctx,
    backend: Backend,
    follow: bool,
    file: Option<String>,
    tail: Option<String>,
    save: Option<PathBuf>,
    list: bool,
    extra: Vec<String>,
) -> Result<ExitCode, String> {
    match backend {
        Backend::Hosted => {
            let mut args: Vec<String> = vec!["phone".into(), "log".into()];
            if let Some(f) = file {
                args.push("--file".into());
                args.push(f);
            }
            if let Some(t) = tail {
                args.push("--tail".into());
                args.push(t);
            }
            if follow {
                args.push("--follow".into());
            }
            if list {
                args.push("--list".into());
            }
            if let Some(s) = save {
                args.push("--save".into());
                args.push(s.to_string_lossy().into_owned());
            }
            args.extend(extra);
            Ok(run_status(oneios(ctx, &args)))
        }
        Backend::Native => {
            if list {
                eprintln!("spesctl: --list is a hosted (oneios-tool) option; the native console is UDP 5140 / op10tool ctl log");
                return Ok(ExitCode::from(2));
            }
            let mut save_file = match save.as_ref() {
                Some(p) => Some(std::fs::File::create(p).map_err(|e| format!("write {}: {e}", p.display()))?),
                None => None,
            };
            let mut seen: Vec<u8> = Vec::new();
            let mut stdout = std::io::stdout();
            if !follow {
                let out = op10tool(ctx, &["ctl", "log"]).output().map_err(|e| {
                    format!(
                        "cannot run {} ctl log: {e}\n  install: cargo install --git https://github.com/akshaynexus/iOSPlus10 op10tool",
                        ctx.op10tool
                    )
                })?;
                print_delta(&mut seen, &out.stdout, &mut stdout, &mut save_file);
                return Ok(if out.status.success() { ExitCode::SUCCESS } else { ExitCode::from(1) });
            }
            // Live: the kernel streams its console to UDP 5140 (CDC-ECM, phone 192.168.7.2,
            // host 192.168.7.1). Listen there when the kernel sends pushes; otherwise poll
            // the command server for the ring (op10tool ctl log).
            let sock = UdpSocket::bind("0.0.0.0:5140").ok();
            let mut pushed = false;
            eprintln!(
                "spesctl: following the live console (UDP 5140 if the phone streams; else `{} ctl log` every 2 s) — Ctrl-C to stop",
                ctx.op10tool
            );
            loop {
                let mut got_push = false;
                if let Some(s) = sock.as_ref() {
                    let _ = s.set_nonblocking(true);
                    let mut buf = [0u8; 65535];
                    if let Ok((n, _)) = s.recv_from(&mut buf) {
                        let _ = stdout.write_all(&buf[..n]);
                        let _ = stdout.flush();
                        if let Some(f) = save_file.as_mut() {
                            let _ = f.write_all(&buf[..n]);
                        }
                        pushed = true;
                        got_push = true;
                    }
                }
                if !got_push {
                    if let Ok(out) = op10tool(ctx, &["ctl", "log"]).output() {
                        if out.status.success() && !out.stdout.is_empty() {
                            print_delta(&mut seen, &out.stdout, &mut stdout, &mut save_file);
                        }
                    }
                }
                std::thread::sleep(Duration::from_secs(if pushed { 1 } else { 2 }));
            }
        }
        Backend::Auto => unreachable!("resolved first"),
    }
}

fn cmd_ctl(ctx: &Ctx, backend: Backend, args: Vec<String>) -> ExitCode {
    match backend {
        Backend::Hosted => {
            eprintln!(
                "spesctl: `ctl` is the native USB command server (op10tool ctl, UDP 5141).\n\
                 A hosted port (OneiOS) is driven through adb: use `spesctl phone ...` or `spesctl --backend hosted ...`."
            );
            ExitCode::from(2)
        }
        _ => {
            let mut c = op10tool(ctx, &["ctl"]);
            c.args(&args);
            run_status(c)
        }
    }
}

fn cmd_phone(ctx: &Ctx, args: Vec<String>) -> ExitCode {
    let mut c = Command::new(&ctx.oneios_tool);
    c.arg("phone").args(&args);
    run_status(c)
}

fn cmd_doctor(ctx: &Ctx) -> ExitCode {
    let have = |bin: &str, arg: &str| -> String {
        match Command::new(bin).arg(arg).stdout(Stdio::piped()).stderr(Stdio::null()).output() {
            Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).lines().next().unwrap_or("ok").to_string(),
            Ok(_) => "present (help failed)".into(),
            Err(_) => "missing".into(),
        }
    };
    let backend = ctx.resolved().unwrap_or(Backend::Native);
    println!("spesctl {}", env!("CARGO_PKG_VERSION"));
    println!("backend: {:?} (requested {:?})", backend, ctx.backend);
    println!("{}: {}", ctx.op10tool, have(&ctx.op10tool, "--help"));
    println!("{}: {}", ctx.oneios_tool, have(&ctx.oneios_tool, "--help"));
    println!("adb: {}", have(&ctx.adb, "version"));
    ExitCode::SUCCESS
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let ctx = Ctx {
        op10tool: cli.op10tool,
        oneios_tool: cli.oneios_tool,
        adb: cli.adb,
        backend: cli.backend,
    };
    if let Cmd::Doctor = cli.cmd {
        return cmd_doctor(&ctx);
    }
    let backend = match ctx.resolved() {
        Ok(b) => b,
        Err(e) => {
            eprintln!("spesctl: {e}");
            return ExitCode::from(2);
        }
    };
    let res = match cli.cmd {
        Cmd::BootLog { file, slots } => cmd_boot_log(&ctx, backend, file, slots),
        Cmd::Panic { file } => cmd_panic(&ctx, backend, file),
        Cmd::Log { follow, file, tail, save, list, extra } => cmd_log(&ctx, backend, follow, file, tail, save, list, extra),
        Cmd::Ctl { args } => Ok(cmd_ctl(&ctx, backend, args)),
        Cmd::Phone { args } => Ok(cmd_phone(&ctx, args)),
        Cmd::Tool { which, args } => {
            let bin = match which {
                ToolName::Op10tool => &ctx.op10tool,
                ToolName::OneiosTool => &ctx.oneios_tool,
            };
            let mut c = Command::new(bin);
            c.args(&args);
            Ok(run_status(c))
        }
        Cmd::Doctor => unreachable!(),
    };
    match res {
        Ok(code) => code,
        Err(e) => {
            eprintln!("spesctl: {e}");
            ExitCode::from(1)
        }
    }
}
