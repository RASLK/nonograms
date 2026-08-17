//! Sideload updates from the GitHub Releases rolling APK.

use anyhow::{Context, Result};
use serde::Deserialize;

const DEFAULT_GITHUB_REPO: &str = "RASLK/nonograms";

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct LatestManifest {
    pub version_code: u32,
    pub version_name: String,
    pub apk_url: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateDecision {
    UpToDate { local: u32 },
    Available { local: u32, remote: LatestManifest },
}

pub fn local_version_code() -> u32 {
    env!("NONOGRAMS_VERSION_CODE").parse().unwrap_or(1)
}

pub fn github_repo() -> &'static str {
    option_env!("NONOGRAMS_GITHUB_REPO").unwrap_or(DEFAULT_GITHUB_REPO)
}

pub fn latest_json_url(repo: &str) -> String {
    format!("https://github.com/{repo}/releases/latest/download/latest.json")
}

pub fn parse_latest_json(json: &str) -> Result<LatestManifest> {
    serde_json::from_str(json).context("parse latest.json")
}

pub fn decide(local: u32, remote: LatestManifest) -> UpdateDecision {
    if remote.version_code > local {
        UpdateDecision::Available { local, remote }
    } else {
        UpdateDecision::UpToDate { local }
    }
}

pub fn fetch_latest(url: &str) -> Result<LatestManifest> {
    let agent = ureq::AgentBuilder::new()
        .timeout(std::time::Duration::from_secs(20))
        .build();
    let response = agent
        .get(url)
        .set("User-Agent", "nonograms-app")
        .call()
        .map_err(|error| anyhow::anyhow!("GET {url}: {error}"))?;
    let body = response.into_string().context("read latest.json")?;
    parse_latest_json(&body)
}

pub fn check_for_update() -> Result<UpdateDecision> {
    let remote = fetch_latest(&latest_json_url(github_repo()))?;
    Ok(decide(local_version_code(), remote))
}

pub fn open_apk(url: &str) -> Result<()> {
    webbrowser::open(url).map_err(|error| anyhow::anyhow!("open apk url: {error}"))
}

#[cfg(test)]
mod tests {
    use super::{LatestManifest, UpdateDecision, decide, latest_json_url, parse_latest_json};

    #[test]
    fn parse_latest_json_reads_version_code() {
        let json =
            r#"{"version_code":12,"version_name":"0.1.0","apk_url":"https://example.com/n.apk"}"#;
        let manifest = parse_latest_json(json).expect("parse");
        assert_eq!(manifest.version_code, 12);
        assert_eq!(manifest.version_name, "0.1.0");
        assert_eq!(manifest.apk_url, "https://example.com/n.apk");
    }

    #[test]
    fn parse_latest_json_rejects_garbage() {
        assert!(parse_latest_json("not-json").is_err());
    }

    #[test]
    fn decide_available_when_remote_greater() {
        let remote = LatestManifest {
            version_code: 8,
            version_name: "0.1.0".into(),
            apk_url: "https://example.com/n.apk".into(),
        };
        assert_eq!(
            decide(3, remote.clone()),
            UpdateDecision::Available { local: 3, remote }
        );
    }

    #[test]
    fn decide_up_to_date_when_remote_not_greater() {
        let remote = LatestManifest {
            version_code: 3,
            version_name: "0.1.0".into(),
            apk_url: "https://example.com/n.apk".into(),
        };
        assert_eq!(decide(3, remote), UpdateDecision::UpToDate { local: 3 });
    }

    #[test]
    fn latest_json_url_uses_github_releases() {
        assert_eq!(
            latest_json_url("RASLK/nonograms"),
            "https://github.com/RASLK/nonograms/releases/latest/download/latest.json"
        );
    }
}
