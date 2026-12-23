//! `~/.config/tutor/tutor.toml`: this PC's devices and the kids' PCs.

use std::{env, fs, path::PathBuf};

use anyhow::{Context, Result};
use serde::Deserialize;

const STARTER: &str = r#"[me]
camera = "/dev/video0"      # C920
mic = "Jabra"               # substring of a PulseAudio source name; "" = default
speakers = ""               # substring of a sink name; "" = default

[[station]]
name = "Logan's PC"
host = "logan"              # ssh target, may be user@host
headset = "Jabra"           # their mic + where your voice plays; "" = their defaults
camera = "/dev/video0"

[[station]]
name = "Danielle's PC"
host = "danielle"
headset = ""
camera = "/dev/video0"

# A PC outside the house, through a Cloudflare tunnel:
# [[station]]
# name = "Another PC"
# host = "them@another-pc"      # the user logged in at the screen
# access = "ssh.example.com"    # hostname of its Cloudflare Access login
# max_kbps = 4000               # cap on the screen video, which their upload carries
"#;

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub me: Me,
    #[serde(rename = "station")]
    pub stations: Vec<StationConfig>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Me {
    #[serde(default = "default_camera")]
    pub camera: String,
    #[serde(default)]
    pub mic: String,
    #[serde(default)]
    pub speakers: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct StationConfig {
    pub name: String,
    pub host: String,
    #[serde(default)]
    pub headset: String,
    #[serde(default = "default_camera")]
    pub camera: String,
    /// Cloudflare Access hostname their SSH goes through; "" = none.
    #[serde(default)]
    pub access: String,
    /// Cap on their screen's video bitrate.
    #[serde(default = "default_max_kbps")]
    pub max_kbps: u32,
}

fn default_max_kbps() -> u32 {
    12_000
}

fn default_camera() -> String {
    "/dev/video0".into()
}

pub fn path() -> PathBuf {
    env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env::var_os("HOME").unwrap_or_default()).join(".config"))
        .join("tutor/tutor.toml")
}

/// Loads the config, writing the starter file on first run.
pub fn load() -> Result<Config> {
    let path = path();
    if !path.exists() {
        fs::create_dir_all(path.parent().unwrap())?;
        fs::write(&path, STARTER)?;
        tracing::info!(path = %path.display(), "config.created");
    }
    let text = fs::read_to_string(&path).with_context(|| format!("read {}", path.display()))?;
    let config: Config = toml::from_str(&text).with_context(|| format!("parse {}", path.display()))?;
    anyhow::ensure!(!config.stations.is_empty(), "{} lists no [[station]]", path.display());
    Ok(config)
}

#[cfg(test)]
mod tests {
    #[test]
    fn starter_parses() {
        let c: super::Config = toml::from_str(super::STARTER).unwrap();
        assert_eq!(c.stations.len(), 2);
        assert_eq!(c.stations[0].headset, "Jabra");
        assert_eq!((c.stations[0].access.as_str(), c.stations[0].max_kbps), ("", 12_000));
        assert_eq!(c.me.mic, "Jabra");
    }

    #[test]
    fn starter_tunnel_example_parses() {
        let (_, example) = super::STARTER.split_once("tunnel:\n").unwrap();
        let example: String = example.lines().map(|l| format!("{}\n", l.trim_start_matches("# "))).collect();
        let c: super::Config = toml::from_str(&format!("[me]\n{example}")).unwrap();
        assert_eq!((c.stations[0].access.as_str(), c.stations[0].max_kbps), ("ssh.example.com", 4_000));
    }
}
