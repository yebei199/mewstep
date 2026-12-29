// SPDX-License-Identifier: GPL-3.0-or-later
//! Atomically select a cursor through niri's watched configuration.
use std::env;
use std::error::Error;
use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;
use std::process::Command;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Backend {
    Embedded,
    External,
}

impl Backend {
    fn detect(version: &str) -> Option<Self> {
        let running = version
            .lines()
            .find_map(|s| s.strip_prefix("Compositor version: "))?;
        if running.contains("-animated-cursor-v1") {
            Some(Self::External)
        } else if running.contains("-mewstep-") {
            Some(Self::Embedded)
        } else {
            None
        }
    }

    fn kitten(self, size: u8) -> String {
        match self {
            Self::Embedded => format!("mewstep-size {size}"),
            Self::External if size == 0 => "animation-theme \"\"".into(),
            Self::External => {
                let path = option_env!("MEWSTEP_MANIFEST").unwrap_or(concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/theme/kitten.json"
                ));
                format!("animation-theme {path:?}\n    animation-size {size}")
            }
        }
    }

    fn preference(self, args: &[String]) -> Option<String> {
        let body = match args {
            [mode] if mode == "system" => self.kitten(0),
            [mode] if mode == "cat" => self.kitten(mewstep::SIZE as u8),
            [size] => self.kitten(size.parse().ok()?),
            [mode, name] if mode == "theme" && valid_name(name) => {
                format!("{}\n    xcursor-theme \"{name}\"", self.kitten(0))
            }
            [mode, path] if mode == "animation" && self == Self::External => {
                let file = fs::canonicalize(path).ok()?;
                if file.extension()? != "json"
                    || !file.with_extension("png").is_file()
                {
                    return None;
                }
                format!(
                    "animation-theme {:?}\n    animation-size 0",
                    file.to_str()?
                )
            }
            _ => return None,
        };
        Some(format!("cursor {{\n    {body}\n}}\n"))
    }
}

fn valid_name(name: &str) -> bool {
    !matches!(name, "" | "." | "..")
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
}

fn main() -> Result<(), Box<dyn Error>> {
    let content = session()?.preference(&env::args().skip(1).collect::<Vec<_>>())
        .ok_or("Usage: mewstep cat | system | theme NAME | SIZE (0-255) | animation PATH.json (external themes only)")?;
    save(&config_dir()?, &content)
}

fn session() -> Result<Backend, Box<dyn Error>> {
    let version = Command::new("niri").args(["msg", "version"]).output()?;
    if !version.status.success() {
        return Err("Cannot contact niri.".into());
    }
    Backend::detect(&String::from_utf8_lossy(&version.stdout)).ok_or_else(
        || "The running compositor needs cursor animation support.".into(),
    )
}

fn config_dir() -> Result<PathBuf, Box<dyn Error>> {
    let base = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| {
            env::var_os("HOME").map(|home| PathBuf::from(home).join(".config"))
        })
        .ok_or("Missing HOME or XDG_CONFIG_HOME")?;
    Ok(base.join("niri"))
}

fn save(dir: &std::path::Path, content: &str) -> Result<(), Box<dyn Error>> {
    let tmp = dir.join(format!(".mewstep-{}", std::process::id()));
    let mut file = File::create_new(&tmp)?;
    if let Err(err) = file
        .write_all(content.as_bytes())
        .and_then(|()| file.sync_all())
        .and_then(|()| fs::rename(&tmp, dir.join("mewstep.kdl")))
    {
        fs::remove_file(tmp)?;
        return Err(err.into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Backend, save};
    fn preference(args: &[String]) -> Option<String> {
        Backend::Embedded.preference(args)
    }
    fn supported(version: &str) -> bool {
        Backend::detect(version) == Some(Backend::Embedded)
    }

    #[test]
    fn external_theme_can_be_disabled_without_legacy_keys() {
        let backend = Backend::detect(
            "Compositor version: 26.12 (abc-animated-cursor-v1)",
        );
        assert_eq!(backend, Some(Backend::External));
        assert_eq!(
            Backend::External.preference(&["system".into()]).as_deref(),
            Some("cursor {\n    animation-theme \"\"\n}\n")
        );
        assert!(Backend::External.kitten(96).contains("animation-size 96"));
        assert!(
            Backend::External
                .preference(&["animation".into(), "/missing".into()])
                .is_none()
        );
    }
    use std::{env, fs};

    #[test]
    fn checks_the_running_session_even_when_the_cli_is_newer() {
        assert!(!supported(
            "Compositor version: stock\nCLI version: 26.04 (rev-mewstep-x)"
        ));
        assert!(supported(
            "Compositor version: 26.04 (rev-mewstep-x)\nCLI version: stock"
        ));
    }

    #[test]
    fn failed_replace_leaves_no_partial_override() -> std::io::Result<()> {
        let dir = env::temp_dir()
            .join(format!("mewstep-test-{}", std::process::id()));
        fs::create_dir(&dir)?;
        let target = dir.join("mewstep.kdl");
        fs::create_dir(&target)?;
        assert!(save(&dir, "bad").is_err());
        assert_eq!(fs::read_dir(&dir)?.count(), 1);
        fs::remove_dir(&target)?;
        assert!(save(&dir, "ok").is_ok());
        assert_eq!(fs::read_to_string(&target)?, "ok");
        fs::remove_file(target)?;
        fs::remove_dir(dir)
    }

    #[test]
    fn modes_replace_the_whole_override() {
        assert_eq!(
            preference(&["system".into()]).as_deref(),
            Some("cursor {\n    mewstep-size 0\n}\n")
        );
        assert_eq!(
            preference(&["cat".into()]).as_deref(),
            Some("cursor {\n    mewstep-size 72\n}\n")
        );
        assert_eq!(
            preference(&["theme".into(), "Bibata-Modern-Ice".into()])
                .as_deref(),
            Some(
                "cursor {\n    mewstep-size 0\n    xcursor-theme \"Bibata-Modern-Ice\"\n}\n"
            )
        );
        assert!(preference(&["theme".into(), "a\"\n}".into()]).is_none());
        assert!(preference(&["256".into()]).is_none());
    }
}
