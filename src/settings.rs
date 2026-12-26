//! The settings.

use std::path::{Path, PathBuf};
use std::{fs, io};

use serde::{Deserialize, Serialize};

use crate::config::APP_ID;

#[derive(Serialize, Deserialize)]
#[serde(default)]
struct Settings {
    run_in_background: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            run_in_background: true,
        }
    }
}

fn settings_path() -> Option<PathBuf> {
    Some(app_dir()?.join("settings.json"))
}

/// The app folder inside the user config folder.
pub fn app_dir() -> Option<PathBuf> {
    Some(dirs::config_dir()?.join(APP_ID))
}

pub fn run_in_background() -> bool {
    settings_path()
        .map(|path| read(&path))
        .unwrap_or_default()
        .run_in_background
}

pub fn set_run_in_background(enable: bool) -> io::Result<()> {
    let path = settings_path().ok_or_else(|| io::Error::other("no config folder"))?;
    let mut settings = read(&path);
    settings.run_in_background = enable;
    write(&path, &settings)
}

fn read(path: &Path) -> Settings {
    fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

fn write(path: &Path, settings: &Settings) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    fs::write(path, serde_json::to_vec(settings)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;

    #[test]
    fn saves_and_defaults_to_on() {
        let dir = env::temp_dir().join(format!("{APP_ID}-test-{}", std::process::id()));
        let path = dir.join("settings.json");
        assert!(read(&path).run_in_background);
        write(
            &path,
            &Settings {
                run_in_background: false,
            },
        )
        .unwrap();
        assert!(!read(&path).run_in_background);
        write(
            &path,
            &Settings {
                run_in_background: true,
            },
        )
        .unwrap();
        assert!(read(&path).run_in_background);
        fs::write(&path, "not json").unwrap();
        assert!(read(&path).run_in_background);
        fs::remove_dir_all(dir).unwrap();
    }
}
