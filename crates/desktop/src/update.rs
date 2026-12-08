use crate::i18n::{Lang, t, tf};
use cargo_packager_updater::reqwest;
use cargo_packager_updater::semver::Version;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

// Updates come from the shared administration server (`admin.rs`, as for the author's other apps): it answers
// `/v1/app/version` with the published version, the installer's address, its SHA-256 and size. The installer is
// downloaded, checked against that SHA-256, and run quietly when the app closes (Windows). The history of
// versions is read from the GitHub releases.
const RELEASES_API: &str = "https://api.github.com/repos/alltoolsmax/Max-Voice-Clone/releases?per_page=100";
const RELEASE_BASE: &str = "https://github.com/alltoolsmax/Max-Voice-Clone/releases";
const TRANSLATED_CHANGELOG: &str = "https://raw.githubusercontent.com/alltoolsmax/Max-Voice-Clone/master/docs/changelog/CHANGELOG_";
/// The first version whose notes are translated.
const TRANSLATED_FROM: &str = "0.10.0";
/// The first Max Voice Clone version.
pub const OLDEST: &str = "0.10.1";
/// A larger installer is refused.
const MAX_PACKAGE: u64 = 1 << 30;

/// A sentence for the screen, or a technical text for the log only.
#[derive(Debug)]
pub enum Failure {
    Said(String),
    Log(String),
}

fn log(e: impl std::fmt::Display) -> Failure {
    Failure::Log(e.to_string())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Auto,
    /// Only point at the download page (macOS, Linux: their installers are downloaded by hand).
    Manual,
    /// A build from a repo checkout.
    Never,
}

pub fn kind() -> Kind {
    if crate::engine::find_resources().is_some_and(|r| r.join("crates").join("desktop").join("Cargo.toml").is_file()) {
        return Kind::Never;
    }
    if cfg!(windows) { Kind::Auto } else { Kind::Manual }
}

pub fn release_page(version: &str) -> String {
    format!("{RELEASE_BASE}/tag/v{version}")
}

/// What `/v1/app/version` publishes, or a GitHub release's Windows installer.
#[derive(Clone, Debug)]
struct Package {
    url: String,
    sha256: String,
    size: u64,
}

#[derive(Clone, Debug)]
pub struct Found {
    pub version: String,
    pub notes: Option<String>,
    /// The notes as the release has them, before [`in_app_language`].
    english: Option<String>,
    /// `None` only in a headless scene ([`Found::preview`]).
    package: Option<Package>,
}

impl Found {
    /// Shows like a real one but cannot be downloaded.
    pub fn preview(version: &str, notes: Option<&str>) -> Self {
        let notes = notes.map(str::to_owned);
        Found { version: version.to_owned(), english: notes.clone(), notes, package: None }
    }
}

fn current() -> Result<Version, String> {
    env!("CARGO_PKG_VERSION").parse().map_err(|e| format!("{e}"))
}

/// `Greater` when `version` is newer than the installed one; an unreadable version sorts as older.
pub fn compare(version: &str) -> std::cmp::Ordering {
    match (Version::parse(version), current()) {
        (Ok(v), Ok(c)) => v.cmp(&c),
        _ => std::cmp::Ordering::Less,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Release {
    pub version: String,
    /// `2026-11-14`, empty when unknown.
    pub date: String,
    pub notes: String,
    english: String,
}

impl Release {
    pub fn new(version: impl Into<String>, date: impl Into<String>, notes: impl Into<String>) -> Self {
        let notes = notes.into();
        Release { version: version.into(), date: date.into(), english: notes.clone(), notes }
    }
}

/// Blocking: the notes again, in the app's language now.
pub fn in_language(mut list: Vec<Release>, found: Option<Found>) -> (Vec<Release>, Option<Found>) {
    for r in &mut list {
        r.notes = r.english.clone();
    }
    in_app_language(list.iter_mut().map(|r| (r.version.as_str(), &mut r.notes)));
    let found = found.map(|mut f| {
        let mut notes = f.english.clone().unwrap_or_default();
        in_app_language([(f.version.as_str(), &mut notes)]);
        f.notes = Some(notes).filter(|n| !n.is_empty());
        f
    });
    (list, found)
}

#[derive(serde::Deserialize)]
struct ApiRelease {
    tag_name: String,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    published_at: Option<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
}

fn client() -> reqwest::Result<reqwest::blocking::Client> {
    reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(30))
        .user_agent(concat!("maxvoice/", env!("CARGO_PKG_VERSION")))
        .build()
}

/// From [`OLDEST`] on, newest first, without drafts and pre-releases. Blocking.
pub fn releases() -> Result<Vec<Release>, Failure> {
    let client = client().map_err(log)?;
    let response = client.get(RELEASES_API).header("Accept", "application/vnd.github+json").send().map_err(log)?;
    let status = response.status();
    if status.as_u16() == 403 || status.as_u16() == 429 {
        return Err(Failure::Said(t("update.rate_limited")));
    }
    if !status.is_success() {
        return Err(Failure::Log(format!("GitHub answered HTTP {status}.")));
    }
    let list: Vec<ApiRelease> = response.json().map_err(log)?;
    let mut list = listed(list);
    in_app_language(list.iter_mut().map(|r| (r.version.as_str(), &mut r.notes)));
    Ok(list)
}

/// The `CHANGELOG_<XX>.md` suffix, as in `docs/readme`; `None` for English.
fn changelog_suffix(lang: Lang) -> Option<&'static str> {
    match lang {
        Lang::En | Lang::Vi => None,
    }
}

/// Each language's changelog, fetched at most once per run; a failed fetch is kept as `None`.
struct Changelogs(Mutex<BTreeMap<&'static str, Option<Arc<str>>>>);

impl Changelogs {
    fn get(&self, suffix: &'static str, fetch: impl FnOnce(&str) -> Result<String, String>) -> Option<Arc<str>> {
        let mut known = self.0.lock().unwrap_or_else(|e| e.into_inner());
        let text = known.entry(suffix).or_insert_with(|| match fetch(suffix) {
            Ok(text) => Some(text.into()),
            Err(e) => {
                eprintln!("maxvoice: release notes stay in English, CHANGELOG_{suffix}.md could not be read: {e}");
                None
            }
        });
        text.clone()
    }
}

static CHANGELOGS: Changelogs = Changelogs(Mutex::new(BTreeMap::new()));

fn download_changelog(suffix: &str) -> Result<String, String> {
    let client = client().map_err(|e| e.to_string())?;
    let response = client.get(format!("{TRANSLATED_CHANGELOG}{suffix}.md")).send().map_err(|e| e.to_string())?;
    let status = response.status();
    if !status.is_success() {
        return Err(format!("HTTP {status}"));
    }
    response.text().map_err(|e| e.to_string())
}

/// The body under `## <version>`, up to the next `## ` heading.
fn section(changelog: &str, version: &str) -> Option<String> {
    let mut lines = changelog.lines();
    lines.find(|l| l.strip_prefix("## ").is_some_and(|h| h.trim() == version))?;
    let body: Vec<&str> = lines.take_while(|l| !l.starts_with("## ")).collect();
    Some(body.join("\n").trim().to_owned()).filter(|b| !b.is_empty())
}

/// Puts each version's section of `changelog` in place of its notes; returns the versions from
/// [`TRANSLATED_FROM`] on that have none and so keep their English notes.
fn translate<'a>(changelog: &str, notes: impl IntoIterator<Item = (&'a str, &'a mut String)>) -> Vec<String> {
    let first = Version::parse(TRANSLATED_FROM).expect("valid TRANSLATED_FROM");
    let mut missing = Vec::new();
    for (version, text) in notes {
        match section(changelog, version) {
            Some(translated) => *text = translated,
            None if Version::parse(version).is_ok_and(|v| v >= first) => missing.push(version.to_owned()),
            None => {}
        }
    }
    missing
}

/// Blocking on the first call in a language.
fn in_app_language<'a>(notes: impl IntoIterator<Item = (&'a str, &'a mut String)>) {
    let Some(suffix) = changelog_suffix(crate::i18n::lang()) else { return };
    let Some(changelog) = CHANGELOGS.get(suffix, download_changelog) else { return };
    let missing = translate(&changelog, notes);
    if !missing.is_empty() {
        eprintln!(
            "maxvoice: CHANGELOG_{suffix}.md has no section for {}; those notes stay in English",
            missing.join(", ")
        );
    }
}

fn listed(list: Vec<ApiRelease>) -> Vec<Release> {
    let oldest = Version::parse(OLDEST).expect("valid OLDEST");
    let mut out: Vec<(Version, Release)> = list
        .into_iter()
        .filter(|r| !r.draft && !r.prerelease)
        .filter_map(|r| {
            let v =
                Version::parse(r.tag_name.trim_start_matches('v')).ok().filter(|v| *v >= oldest && v.pre.is_empty())?;
            let date = r.published_at.as_deref().and_then(|d| d.get(..10)).unwrap_or_default().to_owned();
            Some((v.clone(), Release::new(v.to_string(), date, r.body.unwrap_or_default())))
        })
        .collect();
    out.sort_by(|a, b| b.0.cmp(&a.0));
    out.dedup_by(|a, b| a.0 == b.0);
    out.into_iter().map(|(_, r)| r).collect()
}

fn found(version: String, notes: String, package: Package) -> Found {
    let english = notes;
    let mut notes = english.clone();
    in_app_language([(version.as_str(), &mut notes)]);
    Found {
        version,
        notes: Some(notes).filter(|n| !n.is_empty()),
        english: Some(english).filter(|n| !n.is_empty()),
        package: Some(package),
    }
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
struct ServerVersion {
    ok: Option<bool>,
    message: String,
    version: String,
    url: String,
    sha256: String,
    size: u64,
    notes: String,
}

fn valid_sha(sha: &str) -> bool {
    sha.len() == 64 && sha.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Blocking. `Ok(None)`: this is the newest, or nothing is published yet.
pub fn check() -> Result<Option<Found>, Failure> {
    let Some(server) = crate::admin::server() else { return Ok(None) };
    let millis = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
    let url = format!(
        "{server}/v1/app/version?os={}&arch={}&v={}&m={}&t={millis}",
        crate::admin::os(),
        crate::admin::arch(),
        env!("CARGO_PKG_VERSION"),
        crate::admin::machine()
    );
    let response = client().map_err(log)?.get(url).send().map_err(log)?;
    let status = response.status();
    if status.as_u16() == 404 {
        return Ok(None); // nothing published for this product yet
    }
    if !status.is_success() {
        return Err(Failure::Log(format!("the update server answered HTTP {status}")));
    }
    let v: ServerVersion = response.json().map_err(log)?;
    if v.ok == Some(false) {
        return Err(Failure::Log(format!("the update server refused: {}", v.message)));
    }
    let version = v.version.trim().trim_start_matches('v').to_owned();
    if version.is_empty() || v.url.is_empty() || compare(&version) != std::cmp::Ordering::Greater {
        return Ok(None);
    }
    let sha = v.sha256.trim().to_ascii_lowercase();
    if !v.url.starts_with("https://") || !valid_sha(&sha) || v.size == 0 || v.size > MAX_PACKAGE {
        return Err(Failure::Log("the update server sent no https address, SHA-256 or size".into()));
    }
    Ok(Some(found(version, v.notes, Package { url: v.url, sha256: sha, size: v.size })))
}

/// Blocking. A version from the list (also an older one): its GitHub release's Windows installer, checked against
/// the release's SHA256SUMS.txt. The installed version itself is refused.
pub fn fetch(version: &str) -> Result<Found, Failure> {
    if compare(version) == std::cmp::Ordering::Equal {
        return Err(Failure::Said(tf("update.same_version", &[("version", &version)])));
    }
    if !cfg!(windows) {
        return Err(Failure::Log("only the Windows installer can be installed from the app".into()));
    }
    let name = format!("MaxVoiceClone_{version}_x64-setup.exe");
    let base = format!("{RELEASE_BASE}/download/v{version}/");
    let sums = client().map_err(log)?.get(format!("{base}SHA256SUMS.txt")).send().map_err(log)?;
    if !sums.status().is_success() {
        return Err(Failure::Log(format!("SHA256SUMS.txt of v{version}: HTTP {}", sums.status())));
    }
    let sums = sums.text().map_err(log)?;
    let sha = sums
        .lines()
        .find_map(|l| {
            let (sha, file) = l.split_once(char::is_whitespace)?;
            (file.trim().trim_start_matches('*') == name).then(|| sha.trim().to_ascii_lowercase())
        })
        .filter(|s| valid_sha(s))
        .ok_or_else(|| Failure::Log(format!("{name} is not in SHA256SUMS.txt of v{version}")))?;
    let notes = releases().ok().and_then(|l| l.into_iter().find(|r| r.version == version)).map(|r| r.english).unwrap_or_default();
    Ok(found(version.to_owned(), notes, Package { url: format!("{base}{name}"), sha256: sha, size: 0 }))
}

static READY: Mutex<Option<PathBuf>> = Mutex::new(None);
static RELAUNCH: AtomicBool = AtomicBool::new(false);

/// Blocking. `progress` gets the bytes received so far and the size when known. The installer is kept in the
/// temp folder only when its SHA-256 is the published one.
pub fn download(found: &Found, progress: impl Fn(u64, Option<u64>)) -> Result<(), Failure> {
    let package = found.package.as_ref().ok_or_else(|| Failure::Said(t("update.preview")))?;
    let client = reqwest::blocking::Client::builder()
        // A whole installer on a slow link: 40 MB needs ~6 min at 1 Mbit/s.
        .timeout(Duration::from_secs(30 * 60))
        .user_agent(concat!("maxvoice/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(log)?;
    let mut response = client.get(&package.url).send().map_err(log)?;
    if !response.status().is_success() {
        return Err(Failure::Log(format!("the installer download answered HTTP {}", response.status())));
    }
    let total = response.content_length().or((package.size > 0).then_some(package.size));
    let path = std::env::temp_dir().join(format!("MaxVoiceClone_{}_setup.exe", found.version));
    let mut file = std::fs::File::create(&path).map_err(log)?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 256 * 1024];
    let mut got = 0u64;
    loop {
        let n = response.read(&mut buf).map_err(log)?;
        if n == 0 {
            break;
        }
        got += n as u64;
        if got > MAX_PACKAGE {
            return Err(Failure::Log("the installer is larger than 1 GB".into()));
        }
        hasher.update(&buf[..n]);
        file.write_all(&buf[..n]).map_err(log)?;
        progress(got, total);
    }
    file.flush().map_err(log)?;
    drop(file);
    let sha = crate::admin::hex(&hasher.finalize());
    if sha != package.sha256 {
        let _ = std::fs::remove_file(&path);
        return Err(Failure::Log(format!("the installer's SHA-256 is {sha}, the server published {}", package.sha256)));
    }
    *READY.lock().unwrap_or_else(|e| e.into_inner()) = Some(path);
    Ok(())
}

pub fn discard_pending() {
    if let Some(path) = READY.lock().unwrap_or_else(|e| e.into_inner()).take() {
        let _ = std::fs::remove_file(path);
    }
}

pub fn relaunch_after_install() {
    RELAUNCH.store(true, Ordering::Relaxed);
}

/// Runs the checked installer quietly (Inno Setup waits for this app to end), on the way out of the app.
pub fn install_pending() {
    let Some(path) = READY.lock().unwrap_or_else(|e| e.into_inner()).take() else { return };
    let mut args = vec!["/SILENT", "/SUPPRESSMSGBOXES", "/NORESTART"];
    if RELAUNCH.load(Ordering::Relaxed) {
        args.push("/RELAUNCH=1");
    }
    if let Err(e) = std::process::Command::new(&path).args(&args).spawn() {
        eprintln!("maxvoice: the update could not be installed: {e}");
    }
}

#[allow(dead_code)]
/// A name carrying the old version (as downloaded) changes to the new one; any other name stays.
fn rename_appimage(path: PathBuf, new_version: &str) -> PathBuf {
    let old = format!("_{}_", env!("CARGO_PKG_VERSION"));
    let Some(name) = path.file_name().and_then(|n| n.to_str()).filter(|n| n.contains(&old)) else { return path };
    let renamed = path.with_file_name(name.replacen(&old, &format!("_{new_version}_"), 1));
    if renamed.exists() {
        return path; // never overwrite another file
    }
    match std::fs::rename(&path, &renamed) {
        Ok(()) => renamed,
        Err(e) => {
            eprintln!("maxvoice: the updated AppImage keeps its old name ({e})");
            path
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn api(tag: &str, prerelease: bool) -> ApiRelease {
        ApiRelease {
            tag_name: tag.into(),
            body: Some(format!("notes {tag}")),
            published_at: Some("2026-11-14T16:45:45Z".into()),
            draft: false,
            prerelease,
        }
    }

    #[test]
    fn lists_releases_from_the_oldest_installable_one_newest_first() {
        let got = listed(vec![
            api("v0.2.0", false),
            api("v0.1.5", true),
            api("v0.1.4", false),
            api("v0.3.0", false),
            api("v0.4.0", true),
            api("v0.10.0", false),
        ]);
        let versions: Vec<_> = got.iter().map(|r| r.version.as_str()).collect();
        assert_eq!(versions, ["0.10.0", "0.3.0", "0.2.0"]);
        assert_eq!(got[1].date, "2026-11-14");
        assert_eq!(got[1].notes, "notes v0.3.0");
    }

    const CHANGELOG: &str = "# Changelog\n\n## 0.10.01\n\n* Hundertundeins.\n\n## 0.10.0\n\n* Hundert.\n\n### Details\n\n* Mehr.\n\n## 0.9.4\n\n* Neun.\n";

    #[test]
    fn a_section_runs_from_its_heading_to_the_next_one() {
        assert_eq!(section(CHANGELOG, "0.10.0").as_deref(), Some("* Hundert.\n\n### Details\n\n* Mehr."));
        assert_eq!(section(CHANGELOG, "0.10.01").as_deref(), Some("* Hundertundeins."));
        assert_eq!(section(CHANGELOG, "0.9.4").as_deref(), Some("* Neun."));
        assert_eq!(section(CHANGELOG, "0.10.1"), None);
        assert_eq!(section(CHANGELOG, "0.10"), None);
        assert_eq!(section("## 0.10.0\r\n\r\n* Windows.\r\n", "0.10.0").as_deref(), Some("* Windows."));
        assert_eq!(section("## 0.10.0\n\n## 0.9.4\n", "0.10.0"), None);
    }

    #[test]
    fn notes_without_a_section_stay_in_english() {
        let mut notes = ["english 0.10.2", "english 0.10.0", "english 0.9.4", "english 0.8.0"].map(String::from);
        let versions = ["0.10.2", "0.10.0", "0.9.4", "0.8.0"];
        let missing = translate(CHANGELOG, versions.into_iter().zip(notes.iter_mut()));
        assert_eq!(notes[0], "english 0.10.2");
        assert!(notes[1].starts_with("* Hundert."));
        assert_eq!(notes[2], "* Neun.");
        assert_eq!(notes[3], "english 0.8.0");
        assert_eq!(missing, ["0.10.2"]);
    }

    #[test]
    fn a_changelog_is_fetched_once_even_when_it_fails() {
        let cache = Changelogs(Mutex::new(BTreeMap::new()));
        let calls = std::cell::Cell::new(0);
        let failing = |_: &str| {
            calls.set(calls.get() + 1);
            Err("offline".to_owned())
        };
        assert!(cache.get("DE", failing).is_none());
        assert!(cache.get("DE", failing).is_none());
        let fetched = |s: &str| {
            calls.set(calls.get() + 1);
            Ok(format!("## 0.10.0\n\n* {s}"))
        };
        assert_eq!(cache.get("UK", fetched).as_deref(), Some("## 0.10.0\n\n* UK"));
        assert_eq!(cache.get("UK", fetched).as_deref(), Some("## 0.10.0\n\n* UK"));
        assert_eq!(calls.get(), 2);
    }

    #[test]
    fn every_other_language_has_a_readme_suffix() {
        let readme = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/readme");
        for lang in Lang::ALL {
            match changelog_suffix(lang) {
                Some(suffix) => assert!(readme.join(format!("README_{suffix}.md")).is_file(), "{lang:?}"),
                None => assert_eq!(lang, Lang::En),
            }
        }
    }
}
