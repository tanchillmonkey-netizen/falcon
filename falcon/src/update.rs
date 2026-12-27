use sha2::{Digest, Sha256};
use std::{io::Read, path::PathBuf, time::Duration};

/// Installs a newer release if one exists and returns the path to relaunch.
/// Any failure (offline, no release yet) returns None so the app still opens.
pub fn apply() -> Option<PathBuf> {
    let repo = option_env!("FALCON_REPO")?;
    let mine: u64 = option_env!("FALCON_BUILD")?.parse().ok()?;
    let base = format!("https://github.com/{repo}/releases");
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(3))
        .build();
    let text = |url: String| {
        agent.get(&url).timeout(Duration::from_secs(5)).call().ok()?.into_string().ok()
    };

    let latest: u64 = text(format!("{base}/latest/download/version.txt"))?.trim().parse().ok()?;
    if latest <= mine {
        return None;
    }
    // Pin to one tag so the exe and its checksum always match.
    let release = format!("{base}/download/v{latest}");
    let want = text(format!("{release}/falcon.exe.sha256"))?;

    let mut bytes = Vec::new();
    agent
        .get(&format!("{release}/falcon.exe"))
        .timeout(Duration::from_secs(120))
        .call()
        .ok()?
        .into_reader()
        .read_to_end(&mut bytes)
        .ok()?;
    if !format!("{:x}", Sha256::digest(&bytes)).eq_ignore_ascii_case(want.trim()) {
        return None;
    }

    let exe = std::env::current_exe().ok()?;
    let new = exe.with_extension("new");
    std::fs::write(&new, &bytes).ok()?;
    let replaced = self_replace::self_replace(&new);
    let _ = std::fs::remove_file(&new);
    replaced.ok()?;
    Some(exe)
}
