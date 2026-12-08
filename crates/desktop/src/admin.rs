//! The author's shared administration server (https://active.mrhuynh.net/maxvoice), as for his other apps:
//! it counts the computers that installed Max Voice Clone and those that have it open, and it publishes
//! updates (`update.rs` asks it). Only a hashed machine code, the app version and the system are sent:
//! no name, no file, no voice.

use sha2::{Digest, Sha256};
use std::sync::OnceLock;
use std::time::Duration;

/// `MAXVOICE_SERVER_URL` overrides it (an empty value turns the server off).
pub const SERVER: &str = "https://active.mrhuynh.net/maxvoice";
const PRODUCT: &str = "maxvoice";
/// How often an open app says it is still open.
const PING_EVERY: Duration = Duration::from_secs(30 * 60);

pub fn server() -> Option<String> {
    let url = std::env::var("MAXVOICE_SERVER_URL").unwrap_or_else(|_| SERVER.to_owned());
    let url = url.trim().trim_end_matches('/').to_owned();
    url.starts_with("https://").then_some(url)
}

pub fn os() -> &'static str {
    if cfg!(target_os = "macos") {
        "mac"
    } else if cfg!(target_os = "linux") {
        "linux"
    } else {
        "win"
    }
}

pub fn arch() -> &'static str {
    if cfg!(target_arch = "aarch64") { "arm64" } else { "x64" }
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// A stable code for this computer (unchanged by reinstalling the app): SHA-256 of the system's own machine id.
pub fn machine() -> &'static str {
    static CODE: OnceLock<String> = OnceLock::new();
    CODE.get_or_init(|| {
        let id = system_id().unwrap_or_else(|| std::env::var("COMPUTERNAME").or_else(|_| std::env::var("HOSTNAME")).unwrap_or_default());
        let digest = Sha256::digest(format!("mrhuynh|{PRODUCT}|{}", id.trim()).as_bytes());
        hex(&digest)[..40].to_owned()
    })
}

fn run(cmd: &str, args: &[&str]) -> Option<String> {
    let mut c = std::process::Command::new(cmd);
    c.args(args).stdin(std::process::Stdio::null()).stderr(std::process::Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let out = c.output().ok()?;
    Some(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn system_id() -> Option<String> {
    if cfg!(windows) {
        let out = run("reg", &["query", r"HKLM\SOFTWARE\Microsoft\Cryptography", "/v", "MachineGuid", "/reg:64"])?;
        out.lines().find_map(|l| l.split_once("REG_SZ").map(|(_, v)| v.trim().to_owned())).filter(|v| !v.is_empty())
    } else if cfg!(target_os = "macos") {
        let out = run("ioreg", &["-rd1", "-c", "IOPlatformExpertDevice"])?;
        out.lines()
            .find(|l| l.contains("IOPlatformUUID"))
            .and_then(|l| l.split('"').nth(3).map(str::to_owned))
    } else {
        ["/etc/machine-id", "/var/lib/dbus/machine-id"]
            .iter()
            .find_map(|f| std::fs::read_to_string(f).ok().map(|s| s.trim().to_owned()).filter(|s| !s.is_empty()))
    }
}

pub fn client(timeout: Duration) -> Option<cargo_packager_updater::reqwest::blocking::Client> {
    cargo_packager_updater::reqwest::blocking::Client::builder()
        .timeout(timeout)
        .user_agent(concat!("maxvoice/", env!("CARGO_PKG_VERSION")))
        .build()
        .ok()
}

fn ping_once() {
    let (Some(server), Some(client)) = (server(), client(Duration::from_secs(8))) else { return };
    let url = format!(
        "{server}/v1/app/ping?os={}&arch={}&v={}&m={}",
        os(),
        arch(),
        env!("CARGO_PKG_VERSION"),
        machine()
    );
    // Counting is best effort: no answer changes nothing in the app.
    let _ = client.get(url).send();
}

/// "This computer has Max Voice Clone open", at start and every 30 minutes, on a thread of its own.
pub fn start_pings() {
    std::thread::Builder::new()
        .name("maxvoice-ping".into())
        .spawn(|| loop {
            ping_once();
            std::thread::sleep(PING_EVERY);
        })
        .ok();
}
