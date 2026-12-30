// SPDX-License-Identifier: GPL-3.0-or-later
//! The chosen size survives restarts in a small file. The running kitten notices changes.
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::Result;

/// The largest height that keeps every picture within niri's limits.
pub const LARGEST: u32 = 512;

fn path() -> Result<PathBuf> {
    let home = |name, tail: &str| {
        std::env::var_os(name)
            .map(|dir| PathBuf::from(dir).join(tail))
            .filter(|path| path.is_absolute())
    };
    let base = home("XDG_STATE_HOME", "")
        .or_else(|| home("HOME", ".local/state"))
        .ok_or("neither XDG_STATE_HOME nor HOME is set")?;
    Ok(base.join("mewstep/size"))
}

/// The chosen height, zero for ordinary pointers, or `None` for the size of the artwork.
pub fn size() -> Result<Option<u32>> {
    read(&path()?)
}
fn read(path: &Path) -> Result<Option<u32>> {
    match fs::read_to_string(path) {
        // A damaged file must not take the kitten away.
        Ok(text) => Ok(text.trim().parse().ok().filter(|n| *n <= LARGEST)),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(err.into()),
    }
}

pub fn choose(size: Option<u32>) -> Result<()> {
    write(&path()?, size)
}
fn write(path: &Path, size: Option<u32>) -> Result<()> {
    let Some(size) = size else {
        return match fs::remove_file(path) {
            Err(err) if err.kind() != io::ErrorKind::NotFound => {
                Err(err.into())
            }
            _ => Ok(()),
        };
    };
    fs::create_dir_all(path.parent().ok_or("no parent directory")?)?;
    // Readers see the old choice or the new one, never half of it.
    let draft = path.with_extension(std::process::id().to_string());
    let mut file = File::create(&draft)?;
    writeln!(file, "{size}")?;
    file.sync_all()?;
    Ok(fs::rename(draft, path)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_choice_is_kept_until_it_is_reset() -> Result<()> {
        let dir = std::env::temp_dir()
            .join(format!("mewstep-test-{}", std::process::id()));
        let path = dir.join("deep/size");
        assert_eq!(read(&path)?, None);
        write(&path, None)?;
        for size in [0, 200, LARGEST] {
            write(&path, Some(size))?;
            assert_eq!(read(&path)?, Some(size));
            assert_eq!(fs::read_dir(dir.join("deep"))?.count(), 1);
        }
        for junk in ["", "big", "-1", "513"] {
            fs::write(&path, junk)?;
            assert_eq!(read(&path)?, None, "{junk}");
        }
        write(&path, None)?;
        assert_eq!(read(&path)?, None);
        Ok(fs::remove_dir_all(dir)?)
    }
}
