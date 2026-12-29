// SPDX-License-Identifier: GPL-3.0-or-later
//! Atomically select a cursor through niri's watched configuration.
use std::env;
use std::error::Error;
use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;
use std::process::Command;

fn preference(args: &[String]) -> Option<String> {
    let body = match args {
        [mode] if mode == "system" => "mewstep-size 0".to_owned(),
        [mode] if mode == "cat" => format!("mewstep-size {}", mewstep::SIZE),
        [size] => format!("mewstep-size {}", size.parse::<u8>().ok()?),
        [mode, name]
            if mode == "theme"
                && !name.is_empty()
                && name.chars().all(|c| {
                    c.is_ascii_alphanumeric() || "-_.".contains(c)
                })
                && name != "."
                && name != ".." =>
        {
            format!("mewstep-size 0\n    xcursor-theme \"{name}\"")
        }
        _ => return None,
    };
    Some(format!("cursor {{\n    {body}\n}}\n"))
}

fn main() -> Result<(), Box<dyn Error>> {
    let content = preference(&env::args().skip(1).collect::<Vec<_>>())
        .ok_or("Usage: mewstep cat | system | theme NAME | SIZE (0-255)")?;
    check_session()?;
    save(&config_dir()?, &content)
}

fn check_session() -> Result<(), Box<dyn Error>> {
    let version = Command::new("niri").args(["msg", "version"]).output()?;
    if !version.status.success()
        || !supported(&String::from_utf8_lossy(&version.stdout))
    {
        return Err("The running compositor needs Mewstep support.".into());
    }
    Ok(())
}

fn supported(version: &str) -> bool {
    version.lines().any(|line| {
        line.starts_with("Compositor version: ") && line.contains("-mewstep-")
    })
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
    use super::{preference, save, supported};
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
