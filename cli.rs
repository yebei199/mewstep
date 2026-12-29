// SPDX-License-Identifier: GPL-3.0-or-later
//! Atomically select a cursor through niri's watched configuration.
use std::env;
use std::error::Error;
use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;
use std::process::Command;

/// Baked in by the package. A checkout build uses its own copy.
const MANIFEST: &str = match option_env!("MEWSTEP_MANIFEST") {
    Some(path) => path,
    None => concat!(env!("CARGO_MANIFEST_DIR"), "/theme/kitten.json"),
};

/// The compositor field matters. The CLI can be newer than the running session.
fn supports_themes(version: &str) -> bool {
    version
        .lines()
        .find_map(|s| s.strip_prefix("Compositor version: "))
        .is_some_and(|running| running.contains("-animated-cursor-v1"))
}

/// Size zero draws the theme at its own tile size.
fn animation(path: &str, size: u8) -> String {
    format!("animation-theme {path:?}\n    animation-size {size}")
}

fn preference(args: &[String]) -> Option<String> {
    let native = "animation-theme \"\"";
    let body = match args {
        [mode] if mode == "system" => native.into(),
        [mode] if mode == "cat" => animation(MANIFEST, 0),
        [size] => match size.parse().ok()? {
            0 => native.into(),
            size => animation(MANIFEST, size),
        },
        [mode, name] if mode == "theme" && valid_name(name) => {
            format!("{native}\n    xcursor-theme \"{name}\"")
        }
        [mode, path] if mode == "animation" => {
            let file = fs::canonicalize(path).ok()?;
            if file.extension()? != "json"
                || !file.with_extension("png").is_file()
            {
                return None;
            }
            animation(file.to_str()?, 0)
        }
        _ => return None,
    };
    Some(format!("cursor {{\n    {body}\n}}\n"))
}

fn valid_name(name: &str) -> bool {
    !matches!(name, "" | "." | "..")
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
}

fn main() -> Result<(), Box<dyn Error>> {
    check_session()?;
    let content = preference(&env::args().skip(1).collect::<Vec<_>>())
        .ok_or("Usage: mewstep cat | system | theme NAME | SIZE (0-255) | animation PATH.json")?;
    save(&config_dir()?, &content)
}

fn check_session() -> Result<(), Box<dyn Error>> {
    let version = Command::new("niri").args(["msg", "version"]).output()?;
    if !version.status.success() {
        return Err("Cannot contact niri.".into());
    }
    if !supports_themes(&String::from_utf8_lossy(&version.stdout)) {
        return Err("The running compositor cannot load cursor themes. Log in again if you just upgraded.".into());
    }
    Ok(())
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
    use super::{MANIFEST, preference, save, supports_themes};
    use std::{env, fs};

    fn choose(args: &[&str]) -> Option<String> {
        preference(&args.iter().map(|s| s.to_string()).collect::<Vec<_>>())
    }

    #[test]
    fn checks_the_running_session_even_when_the_cli_is_newer() {
        assert!(!supports_themes(
            "Compositor version: stock\nCLI version: 26.12 (abc-animated-cursor-v1)"
        ));
        assert!(supports_themes(
            "Compositor version: 26.12 (abc-animated-cursor-v1)\nCLI version: stock"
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
        let native = "cursor {\n    animation-theme \"\"\n}\n";
        assert_eq!(choose(&["system"]).as_deref(), Some(native));
        assert_eq!(choose(&["0"]).as_deref(), Some(native));
        assert_eq!(
            choose(&["theme", "Bibata-Modern-Ice"]).as_deref(),
            Some(
                "cursor {\n    animation-theme \"\"\n    xcursor-theme \"Bibata-Modern-Ice\"\n}\n"
            )
        );
        for (arg, size) in [("cat", 0), ("96", 96)] {
            assert_eq!(
                choose(&[arg]).unwrap(),
                format!(
                    "cursor {{\n    animation-theme \"{MANIFEST}\"\n    animation-size {size}\n}}\n"
                )
            );
        }
        assert!(choose(&["theme", "a\"\n}"]).is_none());
        assert!(choose(&["256"]).is_none());
        assert!(choose(&["animation", "/missing"]).is_none());
    }
}
