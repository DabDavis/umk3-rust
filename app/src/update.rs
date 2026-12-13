//! The updater: a build CI made (`release.yml` bakes in `UMK3_COMMIT`)
//! follows the newest release on GitHub and puts a newer program in its own
//! place by itself. A build made anywhere else has no commit and never
//! updates itself.
//!
//! The window (`start`, not `umk3 run` nor `level`, nor with
//! `UMK3_NO_UPDATE` set) starts a thread that reads the release's
//! `update.txt`: its version, the commit it was built from and, a line a
//! system, the program's file, its SHA-256 and its size. Another commit's
//! program is downloaded beside this one (`<exe>.new`), held to that size
//! and hash, and put in this one's place by two renames, the running
//! program aside to `<exe>.old` first: a running program is never written
//! to, which Windows refuses, and a failure between the two puts the old one
//! back. The next start removes `<exe>.old`. A failure anywhere leaves the
//! program as it was, says so on stderr, and the game goes on.
//!
//! The picture's note says how the download goes. Put in place within
//! `WAIT` of the start, outside a match, the window closes and the new
//! program starts with the same arguments (`relaunch_if_requested`); later
//! it starts the next time the game does, or at once from the lobby's
//! UPDATE NOW. While the game runs the thread asks again `FIRST` after the
//! start and then every `EVERY`. The program an update started
//! (`UMK3_UPDATED`) does not ask at its start (no loop, whatever the
//! release says), only later.
//!
//! Testing: `UMK3_UPDATE_URL=<base>` reads `<base>update.txt` and the files
//! beside it (a server of one's own), and a build made with
//! `UMK3_COMMIT=<anything>` follows it; `UMK3_UPDATE_EVERY=<s>` asks again
//! every `s` seconds.

use std::time::Duration;

/// The commit CI built this from (its `GITHUB_SHA`); none for other builds.
pub const COMMIT: Option<&str> = option_env!("UMK3_COMMIT");

/// This system's name in `update.txt`: the programs `release.yml` builds.
pub const PLATFORM: Option<&str> = if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
    Some("linux-x86_64")
} else if cfg!(all(windows, target_arch = "x86_64")) {
    Some("windows-x86_64")
} else if cfg!(target_os = "macos") {
    Some("macos-universal")
} else {
    None
};

/// The newest release (GitHub sends `latest` on to it).
const RELEASE: &str = "https://github.com/DabDavis/umk3-rust/releases/latest/download/";

/// Put in place so soon after the start, the game restarts into it by itself.
pub const WAIT: Duration = Duration::from_secs(30);
/// When the release is asked again while the game runs.
pub const FIRST: Duration = Duration::from_secs(3 * 60);
pub const EVERY: Duration = Duration::from_secs(10 * 60);
/// How long the note says a later update is in place.
const TOLD: Duration = Duration::from_secs(12);

/// One system's program in `update.txt`.
#[derive(Clone, Debug, PartialEq)]
pub struct Build {
    pub platform: String,
    pub file: String,
    pub sha256: String,
    pub size: u64,
}

/// `update.txt`, as `release.yml` writes it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Manifest {
    pub version: String,
    pub commit: String,
    pub builds: Vec<Build>,
}

impl Manifest {
    /// Its lines: `version <tag>`, `commit <sha>` and `build <platform>
    /// <file> <sha256> <size>`; any other line, or one that does not read,
    /// is passed over.
    pub fn parse(s: &str) -> Manifest {
        let mut m = Manifest::default();
        for line in s.lines() {
            match line.split_whitespace().collect::<Vec<_>>().as_slice() {
                ["version", v] => m.version = v.to_string(),
                ["commit", c] => m.commit = c.to_string(),
                ["build", platform, file, sha, size] if sha.len() == 64 && sha.bytes().all(|b| b.is_ascii_hexdigit()) => {
                    if let Ok(size) = size.parse() {
                        m.builds.push(Build { platform: platform.to_string(), file: file.to_string(), sha256: sha.to_ascii_lowercase(), size });
                    }
                }
                _ => {}
            }
        }
        m
    }

    pub fn build(&self, platform: &str) -> Option<&Build> {
        self.builds.iter().find(|b| b.platform == platform)
    }
}

/// Where the updater stands.
#[derive(Clone, Debug, PartialEq)]
pub enum State {
    Checking,
    Downloading { version: String, done: u64, total: u64 },
    /// nothing to do, or it failed (said on stderr)
    Done,
    /// the release's program (`version`) is in place
    Ready { version: String },
}

#[cfg(not(target_arch = "wasm32"))]
pub use native::*;

#[cfg(not(target_arch = "wasm32"))]
mod native {
    use super::*;
    use sha2::{Digest, Sha256};
    use std::io::{Read, Write};
    use std::path::{Path, PathBuf};
    use std::sync::Mutex;
    use std::time::Instant;

    struct Shared {
        state: State,
        since: Instant,
        /// when the program came to be in place
        ready_at: Option<Instant>,
        /// the program's path as it started (Linux names a running program
        /// by its new name once it is moved aside)
        exe: PathBuf,
        relaunch: bool,
    }

    static UPDATER: Mutex<Option<Shared>> = Mutex::new(None);

    fn with<T>(f: impl FnOnce(&mut Shared) -> T) -> Option<T> {
        UPDATER.lock().ok()?.as_mut().map(f)
    }

    fn set(state: State) {
        with(|s| {
            if matches!(state, State::Ready { .. }) && !matches!(s.state, State::Ready { .. }) {
                s.ready_at = Some(Instant::now());
            }
            s.state = state;
        });
    }

    fn side(exe: &Path, ext: &str) -> PathBuf {
        let mut s = exe.as_os_str().to_owned();
        s.push(ext);
        PathBuf::from(s)
    }

    /// The updater's thread (the module's doc).
    pub fn start() {
        let Ok(exe) = std::env::current_exe() else { return };
        // what an update left: the program it replaced, a download cut off
        let _ = std::fs::remove_file(side(&exe, ".old"));
        let _ = std::fs::remove_file(side(&exe, ".new"));
        let test = std::env::var("UMK3_UPDATE_URL").ok();
        let (Some(commit), Some(platform)) = (COMMIT, PLATFORM) else { return };
        if std::env::var_os("UMK3_NO_UPDATE").is_some() {
            return;
        }
        let updated = std::env::var("UMK3_UPDATED").ok();
        if let Some(v) = &updated {
            eprintln!("update: this is {v} now");
        }
        let base = test.unwrap_or_else(|| RELEASE.to_string());
        let every = std::env::var("UMK3_UPDATE_EVERY").ok().and_then(|s| s.trim().parse::<u64>().ok()).filter(|&s| s > 0).map(Duration::from_secs);
        let state = if updated.is_some() { State::Done } else { State::Checking };
        *UPDATER.lock().unwrap() = Some(Shared { state, since: Instant::now(), ready_at: None, exe: exe.clone(), relaunch: false });
        let spawned = std::thread::Builder::new().name("update".into()).spawn(move || {
            // this program's own bytes, before anything is put in its place
            let own = sha256_file(&exe).ok();
            if updated.is_none() {
                look(&base, &exe, commit, platform, own.as_deref(), &mut String::new());
            }
            std::thread::sleep(every.unwrap_or(FIRST));
            let mut said = String::new();
            loop {
                look(&base, &exe, commit, platform, own.as_deref(), &mut said);
                std::thread::sleep(every.unwrap_or(EVERY));
            }
        });
        if spawned.is_err() {
            set(State::Done);
        }
    }

    /// One look at the release, its outcome the state (a failure said once
    /// until it changes: offline, every look would say it).
    fn look(base: &str, exe: &Path, commit: &str, platform: &str, own: Option<&str>, said: &mut String) {
        if with(|s| matches!(s.state, State::Ready { .. })).unwrap_or(false) {
            // (a newer one still: put in the place of the one in place)
        } else {
            set(State::Checking);
        }
        let was = with(|s| s.state.clone()).unwrap_or(State::Done);
        match update(base, exe, commit, platform, own) {
            Ok(Some(version)) => {
                if was != (State::Ready { version: version.clone() }) {
                    eprintln!("update: {version} is in place");
                }
                set(State::Ready { version });
                said.clear();
            }
            Ok(None) => {
                set(if matches!(was, State::Ready { .. }) { was } else { State::Done });
                said.clear();
            }
            Err(e) => {
                if e != *said {
                    eprintln!("update: {e}");
                    *said = e;
                }
                set(if matches!(was, State::Ready { .. }) { was } else { State::Done });
            }
        }
    }

    fn agent() -> ureq::Agent {
        ureq::Agent::config_builder()
            .timeout_connect(Some(Duration::from_secs(10)))
            .timeout_recv_response(Some(Duration::from_secs(30)))
            .timeout_global(Some(Duration::from_secs(15 * 60)))
            .user_agent(format!("umk3/{}", COMMIT.unwrap_or("local")))
            .build()
            .into()
    }

    pub(super) fn sha256_file(p: &Path) -> std::io::Result<String> {
        let mut f = std::fs::File::open(p)?;
        let mut h = Sha256::new();
        let mut buf = vec![0u8; 64 * 1024];
        loop {
            let n = f.read(&mut buf)?;
            if n == 0 {
                break;
            }
            h.update(&buf[..n]);
        }
        Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
    }

    /// The release asked: another commit's program, put in this one's place
    /// (or found there already); its version, or None when there is nothing
    /// to do.
    pub(super) fn update(base: &str, exe: &Path, commit: &str, platform: &str, own: Option<&str>) -> Result<Option<String>, String> {
        let url = format!("{base}update.txt");
        let text = agent().get(&url).call().map_err(|e| format!("{url}: {e}"))?.body_mut().with_config().limit(64 * 1024).read_to_string().map_err(|e| format!("{url}: {e}"))?;
        let m = Manifest::parse(&text);
        if m.commit.is_empty() {
            return Err(format!("{url} names no commit"));
        }
        if m.commit.eq_ignore_ascii_case(commit) {
            return Ok(None);
        }
        let b = m.build(platform).ok_or_else(|| format!("{url} has no {platform} program"))?;
        if own.is_some_and(|o| o == b.sha256) {
            return Ok(None);
        }
        if b.file.contains(['/', '\\']) || b.file.starts_with('.') {
            return Err(format!("{url} names the file {:?}", b.file));
        }
        let version = if m.version.is_empty() { m.commit[..m.commit.len().min(7)].to_string() } else { m.version.clone() };
        let in_place = sha256_file(exe).ok();
        if in_place.as_deref() == Some(b.sha256.as_str()) {
            // (another window of the game put it there, or an earlier look)
            return Ok(Some(version));
        }
        let new = side(exe, ".new");
        let src = format!("{base}{}", b.file);
        eprintln!("update: downloading {version} ({} bytes)", b.size);
        set(State::Downloading { version: version.clone(), done: 0, total: b.size });
        if let Err(e) = download(&src, &new, b, &version) {
            let _ = std::fs::remove_file(&new);
            return Err(e);
        }
        if sha256_file(&new).ok().as_deref() != Some(b.sha256.as_str()) {
            let _ = std::fs::remove_file(&new);
            return Err(format!("{src}: its SHA-256 is not the one update.txt names"));
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(exe).map_or(0o755, |m| m.permissions().mode()) | 0o111;
            let _ = std::fs::set_permissions(&new, std::fs::Permissions::from_mode(mode));
        }
        let fail = |e: std::io::Error, what: &Path| {
            let _ = std::fs::remove_file(&new);
            format!("{}: {e}", what.display())
        };
        if in_place.is_some() && in_place.as_deref() != own {
            // what is in place is an update not yet run: replaced outright
            std::fs::rename(&new, exe).map_err(|e| fail(e, exe))?;
        } else {
            let old = side(exe, ".old");
            let _ = std::fs::remove_file(&old);
            std::fs::rename(exe, &old).map_err(|e| fail(e, exe))?;
            if let Err(e) = std::fs::rename(&new, exe) {
                let _ = std::fs::rename(&old, exe);
                return Err(fail(e, exe));
            }
        }
        Ok(Some(version))
    }

    fn download(url: &str, to: &Path, b: &Build, version: &str) -> Result<(), String> {
        let mut resp = agent().get(url).call().map_err(|e| format!("{url}: {e}"))?;
        let mut body = resp.body_mut().with_config().limit(b.size + 1).reader();
        let mut f = std::fs::File::create(to).map_err(|e| format!("{}: {e}", to.display()))?;
        let mut buf = vec![0u8; 64 * 1024];
        let mut done = 0u64;
        loop {
            let n = body.read(&mut buf).map_err(|e| format!("{url}: {e} at {done} of {} bytes", b.size))?;
            if n == 0 {
                break;
            }
            f.write_all(&buf[..n]).map_err(|e| format!("{}: {e}", to.display()))?;
            done += n as u64;
            set(State::Downloading { version: version.to_string(), done, total: b.size });
        }
        f.sync_all().map_err(|e| format!("{}: {e}", to.display()))?;
        if done != b.size {
            return Err(format!("{url}: {done} bytes, where update.txt says {}", b.size));
        }
        Ok(())
    }

    /// The note on the picture: the download, and the program in place.
    pub fn line() -> Option<String> {
        with(|s| match &s.state {
            State::Downloading { done, total, .. } => Some(format!("Downloading the update: {}%", done * 100 / (*total).max(1))),
            State::Ready { .. } if s.relaunch => Some("Starting the update".into()),
            State::Ready { .. } if s.ready_at.is_some_and(|t| t.elapsed() < TOLD) => Some("The update is downloaded: it starts next time".into()),
            _ => None,
        })
        .flatten()
    }

    /// The version of a program in place other than this one.
    pub fn ready() -> Option<String> {
        with(|s| match &s.state {
            State::Ready { version } => Some(version.clone()),
            _ => None,
        })
        .flatten()
    }

    /// Each frame of the game: a program put in place soon after the start
    /// is restarted into at once, outside a match (`busy`).
    pub fn frame(busy: bool) {
        with(|s| {
            if !busy && matches!(s.state, State::Ready { .. }) && s.ready_at.is_some_and(|t| t.duration_since(s.since) < WAIT) {
                s.relaunch = true;
            }
        });
    }

    /// UPDATE NOW: the program in place starts once the window closes.
    /// False when there is none.
    pub fn restart() -> bool {
        with(|s| {
            s.relaunch = matches!(s.state, State::Ready { .. });
            s.relaunch
        })
        .unwrap_or(false)
    }

    /// The window is to close, for the program in place to start.
    pub fn relaunching() -> bool {
        with(|s| s.relaunch).unwrap_or(false)
    }

    /// After the window closed: the program in place started, with these
    /// arguments, when a restart was asked for.
    pub fn relaunch_if_requested(args: &[String]) {
        let Some((exe, version)) = with(|s| match (&s.state, s.relaunch) {
            (State::Ready { version }, true) => Some((s.exe.clone(), version.clone())),
            _ => None,
        })
        .flatten() else {
            return;
        };
        match std::process::Command::new(&exe).args(args.iter().skip(1)).env("UMK3_UPDATED", &version).spawn() {
            Ok(_) => eprintln!("update: started {version}"),
            Err(e) => eprintln!("update: {}: {e}", exe.display()),
        }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn manifest() {
        let sha = "ab".repeat(32);
        let m = Manifest::parse(&format!("version dev-1\ncommit abc\nbuild linux-x86_64 umk3-linux-x86_64 {sha} 123\nbuild x y zz 1\njunk\n"));
        assert_eq!((m.version.as_str(), m.commit.as_str(), m.builds.len()), ("dev-1", "abc", 1));
        assert_eq!(m.build("linux-x86_64").map(|b| b.size), Some(123));
    }

    /// A release of its own on disk (file://-less: a tiny HTTP server), a
    /// program put in place by the two renames and the old one aside.
    #[test]
    fn swap() {
        use std::io::{Read, Write};
        let dir = std::env::temp_dir().join(format!("umk3-update-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("umk3");
        std::fs::write(&exe, b"old program").unwrap();
        let new = b"the new program".to_vec();
        let sha = native::sha256_file(&{
            let p = dir.join("n");
            std::fs::write(&p, &new).unwrap();
            p
        })
        .unwrap();
        let manifest = format!("version dev-9\ncommit fff\nbuild linux-x86_64 prog {sha} {}\n", new.len());
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        std::thread::spawn(move || {
            for s in l.incoming().take(2) {
                let mut s = s.unwrap();
                let mut req = [0u8; 2048];
                let n = s.read(&mut req).unwrap();
                let body: Vec<u8> = if String::from_utf8_lossy(&req[..n]).contains("update.txt") { manifest.clone().into_bytes() } else { new.clone() };
                write!(s, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len()).unwrap();
                s.write_all(&body).unwrap();
            }
        });
        let own = native::sha256_file(&exe).unwrap();
        let base = format!("http://127.0.0.1:{port}/");
        let v = native::update(&base, &exe, "aaa", "linux-x86_64", Some(&own)).unwrap();
        assert_eq!(v.as_deref(), Some("dev-9"));
        assert_eq!(std::fs::read(&exe).unwrap(), b"the new program");
        assert_eq!(std::fs::read(dir.join("umk3.old")).unwrap(), b"old program");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
