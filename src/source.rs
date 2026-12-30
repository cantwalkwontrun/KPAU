//! Release selection and downloads. No shell, installers or archive paths are executed.
use anyhow::{Context, Result, bail, ensure};
use reqwest::{blocking::Client, redirect};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    io::{Cursor, Read},
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use url::Url;
pub const FAVICON_FEED: &str =
    "https://raw.githubusercontent.com/cantwalkwontrun/KeepassFaviconExtractor/master/update.txt";
pub const MAX: usize = 32 * 1024 * 1024;
pub const FLUENT: &str = "WestMc002/KeePass-Fluent-Theme";
pub const DLL: &str = "FluentTheme.dll";
pub fn hash(data: &[u8]) -> String {
    format!("{:x}", Sha256::digest(data))
}
pub fn valid_hash(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())
}
pub fn version(s: &str) -> Result<[u32; 4]> {
    let mut v = [0; 4];
    let s = s.trim().trim_start_matches(['v', 'V']);
    for (i, p) in s.split('.').enumerate() {
        ensure!(
            i < 4 && !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()),
            "Use a numeric version like 1.53 or 2.0.1"
        );
        v[i] = p.parse()?;
    }
    Ok(v)
}
pub fn repo(s: &str) -> Result<String> {
    let s = s
        .trim()
        .trim_start_matches("https://github.com/")
        .trim_end_matches('/');
    // "releases" can be the repository name itself.
    let s = s
        .strip_suffix("/releases")
        .filter(|path| path.contains('/'))
        .unwrap_or(s)
        .trim_end_matches(".git");
    ensure!(
        s.len() < 160
            && s.split('/').count() == 2
            && s.split('/').all(|p| !p.is_empty()
                && !p.starts_with('.')
                && p.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))),
        "Enter a public GitHub repository URL or owner/repository"
    );
    Ok(s.into())
}
pub fn filename(s: &str) -> bool {
    let stem = s
        .split('.')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_uppercase();
    let ext = s.to_ascii_lowercase();
    !stem.is_empty()
        && !s.starts_with(' ')
        && s.len() < 150
        && (ext.ends_with(".dll") || ext.ends_with(".plgx"))
        && !["CON", "PRN", "AUX", "NUL", "CLOCK$"].contains(&stem.as_str())
        && !(stem.len() == 4
            && (stem.starts_with("COM") || stem.starts_with("LPT"))
            && stem.as_bytes()[3].is_ascii_digit())
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-. _()+".contains(&b))
}
#[derive(Default, Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default)]
pub struct Feed {
    pub repo: String,
    pub asset: String,
    pub zip: bool,
    pub beta: bool,
    pub url: String,
    pub pin: String,
    pub ver: String,
}
#[derive(Default, Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default)]
pub struct Release {
    pub tag: String,
    pub url: String,
    pub digest: String,
    pub asset: String,
    pub notes: String,
    pub date: String,
    pub beta: bool,
}
#[derive(Deserialize)]
struct Github {
    tag_name: String,
    prerelease: bool,
    draft: bool,
    body: Option<String>,
    published_at: Option<String>,
    assets: Vec<Asset>,
}
#[derive(Deserialize)]
struct Asset {
    name: String,
    browser_download_url: String,
    digest: Option<String>,
    size: u64,
    state: String,
}
pub(crate) fn allowed(u: &Url) -> bool {
    u.scheme() == "https"
        && u.username().is_empty()
        && u.password().is_none()
        && u.port().is_none()
        && u.fragment().is_none()
        && matches!(u.host(),Some(url::Host::Domain(h)) if h.contains('.')&&!h.ends_with(".local")&&!h.ends_with(".localhost"))
}
fn github_host(u: &Url) -> bool {
    matches!(
        u.host_str(),
        Some(
            "github.com"
                | "api.github.com"
                | "release-assets.githubusercontent.com"
                | "objects.githubusercontent.com"
                | "github-releases.githubusercontent.com"
        )
    )
}
// A failed API lookup must not stall github.com release files or other hosts.
static API_RETRY: AtomicU64 = AtomicU64::new(0);
fn now_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn retry_time(status: u16, h: &reqwest::header::HeaderMap, now: u64) -> Option<u64> {
    let number = |name: &str| h.get(name)?.to_str().ok()?.parse::<u64>().ok();
    let exhausted = number("x-ratelimit-remaining") == Some(0);
    let reset = number("x-ratelimit-reset").filter(|t| exhausted && *t > now);
    let wait = number("retry-after")
        .and_then(|s| now.checked_add(s))
        .filter(|t| *t > now);
    match status {
        429 => Some(wait.max(reset).unwrap_or(now + 60)),
        403 if exhausted || wait.is_some() => Some(wait.max(reset).unwrap_or(now + 60)),
        200..=299 => reset,
        _ => None,
    }
}
#[derive(Debug)]
pub(crate) struct ApiLimit(u64);
impl std::fmt::Display for ApiLimit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let minute = (self.0 % 86400) / 60;
        write!(
            f,
            "GitHub’s API rate limit has been reached. Try again after {:02}:{:02}:{:02} UTC.",
            minute / 60,
            minute % 60,
            self.0 % 60
        )
    }
}
impl std::error::Error for ApiLimit {}
fn check_quota(now: u64, until: u64) -> Result<()> {
    ensure!(now >= until, ApiLimit(until));
    Ok(())
}
fn fixed_metadata_url(url: &str) -> bool {
    matches!(url, "https://keepass.info/plugins.html" | FAVICON_FEED)
}
fn require_complete_response(status: reqwest::StatusCode) -> Result<()> {
    ensure!(
        status == reqwest::StatusCode::OK,
        "Unexpected download status: {status}"
    );
    Ok(())
}
pub(crate) fn fetch(s: &str, github: bool, max: usize) -> Result<Vec<u8>> {
    let u = Url::parse(s)?;
    ensure!(
        allowed(&u) && (!github || github_host(&u)),
        "Expected a public HTTPS download"
    );
    use std::sync::OnceLock;
    static POOL: [OnceLock<reqwest::Result<Client>>; 2] = [const { OnceLock::new() }; 2];
    let client = POOL[github as usize]
        .get_or_init(|| {
            Client::builder()
                .https_only(true)
                .user_agent(concat!("KPAU/", env!("CARGO_PKG_VERSION")))
                .connect_timeout(Duration::from_secs(8))
                .timeout(Duration::from_secs(45))
                .redirect(redirect::Policy::custom(move |a| {
                    if a.previous()
                        .first()
                        .is_some_and(|u| fixed_metadata_url(u.as_str()))
                    {
                        return a.stop();
                    }
                    if a.previous().len() < 6
                        && allowed(a.url())
                        && (!github || github_host(a.url()))
                    {
                        a.follow()
                    } else {
                        a.error("Unexpected download redirect")
                    }
                }))
                .build()
        })
        .as_ref()
        .map_err(|e| anyhow::anyhow!("Cannot initialise HTTPS: {e}"))?;
    let api = github && u.host_str() == Some("api.github.com");
    if api {
        check_quota(now_seconds(), API_RETRY.load(Ordering::Relaxed))?;
    }
    let r = client.get(u).send().map_err(|e| e.without_url())?;
    if api && r.url().host_str() == Some("api.github.com") {
        let now = now_seconds();
        if let Some(until) = retry_time(r.status().as_u16(), r.headers(), now) {
            API_RETRY.fetch_max(until, Ordering::Relaxed);
            if !r.status().is_success() {
                check_quota(now, until)?;
            }
        }
    }
    let r = r.error_for_status().map_err(|e| e.without_url())?;
    require_complete_response(r.status())?;
    ensure!(
        r.content_length().unwrap_or(0) <= max as u64,
        "Download too large"
    );
    read_limit(r, max)
}
pub(crate) fn read_limit(r: impl Read, max: usize) -> Result<Vec<u8>> {
    let mut b = vec![];
    r.take(max as u64 + 1).read_to_end(&mut b)?;
    ensure!(
        !b.is_empty() && b.len() <= max,
        "Empty or oversized download"
    );
    Ok(b)
}
fn safe_tag(t: &str) -> bool {
    !t.is_empty()
        && t.len() < 96
        && t.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-+".contains(&b))
        && t != "."
        && t != ".."
}
pub fn releases(owner: &str, beta: bool) -> Result<Vec<Release>> {
    let id = repo(owner)?;
    let path = if beta { "?per_page=15" } else { "/latest" };
    let body = fetch(
        &format!("https://api.github.com/repos/{id}/releases{path}"),
        true,
        4 * 1024 * 1024,
    )?;
    let g: Github = if beta {
        serde_json::from_slice::<Vec<Github>>(&body)?
            .into_iter()
            .filter(|x| !x.draft)
            .max_by_key(|x| x.published_at.clone())
            .context("No published releases")?
    } else {
        serde_json::from_slice(&body)?
    };
    ensure!(
        !g.draft && (beta || !g.prerelease) && safe_tag(&g.tag_name),
        "Unsupported release tag"
    );
    let mut out = vec![];
    for a in g.assets {
        let lower = a.name.to_ascii_lowercase();
        if !(filename(&a.name) || lower.ends_with(".zip"))
            || a.size > MAX as u64
            || a.state != "uploaded"
            || a.name.len() > 180
        {
            continue;
        }
        let url = Url::parse(&a.browser_download_url)?;
        let prefix = format!("/{id}/releases/download/{}/", g.tag_name);
        ensure!(
            url.host_str() == Some("github.com")
                && url
                    .path()
                    .to_ascii_lowercase()
                    .starts_with(&prefix.to_ascii_lowercase())
                && allowed(&url),
            "Repository or release source changed"
        );
        let digest = a
            .digest
            .as_deref()
            .unwrap_or("")
            .strip_prefix("sha256:")
            .unwrap_or("");
        if !valid_hash(digest) {
            continue;
        }
        out.push(Release {
            tag: g.tag_name.clone(),
            url: url.into(),
            digest: digest.into(),
            asset: a.name,
            notes: g.body.as_deref().unwrap_or("").chars().take(3500).collect(),
            date: g.published_at.clone().unwrap_or_default(),
            beta: g.prerelease,
        });
    }
    ensure!(
        !out.is_empty(),
        "No DLL, PLGX or ZIP under 32 MiB with a GitHub SHA-256 digest. Use a pinned HTTPS download instead."
    );
    Ok(out)
}
pub fn resolve(f: &Feed) -> Result<Release> {
    if f.repo.is_empty() {
        ensure!(
            allowed(&Url::parse(&f.url)?) && valid_hash(&f.pin),
            "Provide a public HTTPS URL and its SHA-256"
        );
        version(&f.ver)?;
        return Ok(Release {
            tag: f.ver.clone(),
            asset: if f.zip { "Pinned ZIP" } else { "Pinned file" }.into(),
            url: f.url.clone(),
            digest: f.pin.to_ascii_lowercase(),
            ..Default::default()
        });
    }
    ensure!(repo(&f.repo)? == f.repo, "Invalid source");
    let candidates = releases(&f.repo, f.beta)?;
    candidates
        .into_iter()
        .find(|r| {
            r.asset == f.asset
                || (!f.asset.is_empty()
                    && f.asset
                        .replace("{tag}", &r.tag)
                        .replace("{version}", r.tag.trim_start_matches(['v', 'V']))
                        == r.asset)
        })
        .context("Release filename changed. Review the source before updating.")
}
pub fn extract(data: &[u8], target: &str) -> Result<Vec<u8>> {
    let mut z = zip::ZipArchive::new(Cursor::new(data))?;
    ensure!(z.len() <= 256, "Too many files in ZIP");
    let mut result = None;
    for i in 0..z.len() {
        let f = z.by_index(i)?;
        let n = f.name()?.into_owned();
        if !f.is_file() {
            continue;
        }
        let Some(base) = n.rsplit(['/', '\\']).next() else {
            continue;
        };
        if base.eq_ignore_ascii_case(target) {
            ensure!(
                result.is_none()
                    && !f.encrypted()
                    && !f.is_symlink()
                    && f.size() <= MAX as u64
                    && !n.contains([':', '\\'])
                    && !n.split('/').any(|s| s == ".." || s == "." || s.is_empty()),
                "Unsafe or duplicate ZIP member"
            );
            result = Some(read_limit(f, MAX)?);
        } else if ["dll", "plgx", "exe", "msi", "com", "bat", "cmd", "ps1"]
            .iter()
            .any(|ext| {
                base.rsplit('.')
                    .next()
                    .is_some_and(|s| s.eq_ignore_ascii_case(ext))
            })
        {
            bail!("This archive includes other executables or plugins. Install it manually.")
        }
    }
    result.context("This ZIP does not contain the installed plugin filename")
}
// Only reuse checks made by this worker, never a release from state.json alone.
thread_local! {
    static RECENT: std::cell::RefCell<Vec<(std::time::Instant, Feed, Release)>> = const {std::cell::RefCell::new(Vec::new())};
}
const REUSE: Duration = Duration::from_secs(15 * 60);
pub(crate) fn remember_check(f: &Feed, r: &Release) {
    if f.repo.is_empty() {
        return;
    }
    RECENT.with_borrow_mut(|entries| {
        entries.retain(|(at, feed, _)| feed != f && at.elapsed() < REUSE);
        if entries.len() >= 128 {
            entries.remove(0);
        }
        entries.push((std::time::Instant::now(), f.clone(), r.clone()));
    });
}
pub(crate) fn recently_checked(f: &Feed, r: &Release) -> bool {
    RECENT.with_borrow(|entries| {
        entries
            .iter()
            .any(|(at, feed, release)| feed == f && release == r && at.elapsed() < REUSE)
    })
}
pub fn download(f: &Feed, target: &str, expected: &Release) -> Result<Vec<u8>> {
    let r = resolve(f)?;
    ensure!(
        expected.tag == r.tag && expected.digest == r.digest && expected.url == r.url,
        "The release changed. Check again before updating."
    );
    remember_check(f, &r);
    download_resolved(f, target, &r)
}
// Always hash the actual download, including when the release was already checked.
pub(crate) fn checked_asset(r: &Release, github: bool) -> Result<Vec<u8>> {
    let raw = fetch(&r.url, github, MAX)?;
    ensure!(
        hash(&raw) == r.digest,
        "SHA-256 mismatch. Nothing was installed."
    );
    Ok(raw)
}
pub(crate) fn download_resolved(f: &Feed, target: &str, r: &Release) -> Result<Vec<u8>> {
    let raw = checked_asset(r, !f.repo.is_empty())?;
    let zip = if f.repo.is_empty() {
        f.zip
    } else {
        r.asset.to_ascii_lowercase().ends_with(".zip")
    };
    if zip {
        extract(&raw, target)
    } else {
        ensure!(
            f.repo.is_empty()
                || r.asset
                    .rsplit('.')
                    .next()
                    .unwrap_or("")
                    .eq_ignore_ascii_case(target.rsplit('.').next().unwrap_or("")),
            "Plugin type changed"
        );
        Ok(raw)
    }
}
pub(crate) fn dll_header(data: &[u8]) -> Result<usize> {
    ensure!(data.starts_with(b"MZ") && data.len() >= 256, "Invalid DLL");
    let p = u32::from_le_bytes(data[60..64].try_into()?) as usize;
    ensure!(
        p + 256 <= data.len() && &data[p..p + 4] == b"PE\0\0" && data[p + 23] & 0x20 != 0,
        "Expected a Windows DLL"
    );
    Ok(p)
}
pub fn payload(data: &[u8], target: &str) -> Result<()> {
    ensure!(filename(target) && data.len() <= MAX, "Unsupported plugin");
    if target.to_ascii_lowercase().ends_with(".plgx") {
        ensure!(
            data.starts_with(&[0x19, 0x07, 0xd9, 0x65, 0x03, 0x05, 0xdd, 0x3d]) && data.len() > 32,
            "Invalid PLGX header"
        );
    } else {
        let p = dll_header(data)?;
        let clr = p
            + 24
            + match u16::from_le_bytes(data[p + 24..p + 26].try_into()?) {
                0x10b => 96,
                0x20b => 112,
                _ => bail!("Unsupported PE format"),
            }
            + 14 * 8;
        ensure!(
            data[clr..clr + 4] != [0u8; 4] && data.windows(4).any(|v| v == b"BSJB"),
            "Expected a managed plugin DLL"
        );
    }
    Ok(())
}

#[cfg(test)]
mod source_tests {
    use super::*;
    use reqwest::header::HeaderMap;

    #[test]
    fn releases_suffix_requires_a_repository_path() {
        assert_eq!(repo("owner/releases").unwrap(), "owner/releases");
        assert_eq!(
            repo("https://github.com/owner/releases/releases/").unwrap(),
            "owner/releases"
        );
        assert_eq!(repo("owner/plugin/releases").unwrap(), "owner/plugin");
        assert!(repo("owner/plugin/releases/releases").is_err());
    }

    #[test]
    fn only_complete_downloads_are_accepted() {
        use reqwest::StatusCode;
        assert!(require_complete_response(StatusCode::OK).is_ok());
        for status in [
            StatusCode::FOUND,
            StatusCode::NOT_MODIFIED,
            StatusCode::PARTIAL_CONTENT,
            StatusCode::NO_CONTENT,
        ] {
            assert!(require_complete_response(status).is_err());
        }
    }

    #[test]
    fn quota_is_not_a_permission_error() {
        let mut h = HeaderMap::new();
        assert_eq!(retry_time(403, &h, 100), None);
        assert_eq!(retry_time(429, &h, 100), Some(160));
        h.insert("x-ratelimit-remaining", "0".parse().unwrap());
        h.insert("x-ratelimit-reset", "150".parse().unwrap());
        assert_eq!(retry_time(403, &h, 100), Some(150));
        assert_eq!(retry_time(200, &h, 100), Some(150));
        assert_eq!(retry_time(404, &h, 100), None);
        h.insert("retry-after", "90".parse().unwrap());
        assert_eq!(retry_time(429, &h, 100), Some(190));
        assert!(
            check_quota(149, 150)
                .unwrap_err()
                .to_string()
                .contains("00:02:30 UTC")
        );
        assert!(check_quota(149, 150).unwrap_err().is::<ApiLimit>());
        assert!(check_quota(150, 150).is_ok());
    }
    #[test]
    fn only_a_recent_exact_release_is_reusable() {
        let mut feed = Feed {
            repo: FLUENT.into(),
            asset: DLL.into(),
            ..Default::default()
        };
        let mut release = Release {
            tag: "v1.66".into(),
            asset: DLL.into(),
            digest: "b".repeat(64),
            ..Default::default()
        };
        assert!(!recently_checked(&feed, &release));
        remember_check(&feed, &release);
        assert!(recently_checked(&feed, &release));
        feed.beta = true;
        assert!(!recently_checked(&feed, &release));
        feed.beta = false;
        release.url = "https://github.com/example/other".into();
        assert!(!recently_checked(&feed, &release));
        release.url.clear();
        release.digest = "a".repeat(64);
        assert!(!recently_checked(&feed, &release));
        remember_check(&feed, &release);
        RECENT.with_borrow_mut(|v| v[0].0 -= REUSE);
        assert!(!recently_checked(&feed, &release));
    }
}
