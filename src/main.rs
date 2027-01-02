// SPDX-License-Identifier: GPL-3.0-or-later
//! A paper kitten that chases the pointer. niri reports what the pointer does and shows the
//! pictures this program sends back.
mod chase;
mod companion;
mod edge;
mod graph;
mod layers;
mod needle;
mod outing;
mod perch;
mod playback;
mod settings;
#[cfg(test)]
mod tests;
mod theme;
mod thread;
mod trail;
mod writing;
mod yarn;

use std::io;
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::process::ExitCode;

use companion::{Companion, End};
use theme::Theme;

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// Return an error unless the condition holds.
macro_rules! ensure {
    ($condition:expr, $($message:tt)+) => {
        if !$condition {
            return Err(format!($($message)+).into());
        }
    };
}
use ensure;

const USAGE: &str = "\
Usage: mewstep run [THEME.json]   draw the pointer of the running niri session
       mewstep cat                show the kitten at its own size
       mewstep SIZE               show it this many pixels high (1-512)
       mewstep system             show ordinary pointers";

#[derive(Debug, PartialEq)]
enum Command<'a> {
    Run(Option<&'a Path>),
    Choose(Option<u32>),
}

fn parse<'a>(args: &[&'a str]) -> Option<Command<'a>> {
    Some(match args {
        ["run"] => Command::Run(None),
        ["run", theme] => Command::Run(Some(Path::new(*theme))),
        ["cat"] => Command::Choose(None),
        ["system"] => Command::Choose(Some(0)),
        [size] => {
            let size = size.parse().ok()?;
            Command::Choose(
                (1..=settings::LARGEST)
                    .contains(&size)
                    .then_some(Some(size))?,
            )
        }
        _ => return None,
    })
}

fn run(theme: Option<&Path>) -> Result<ExitCode> {
    let theme = theme.map_or_else(Theme::builtin, Theme::read)?;
    let socket = companion::socket()?;
    let stream = match UnixStream::connect(&socket) {
        Ok(stream) => stream,
        Err(err) if err.kind() == io::ErrorKind::NotFound => {
            // Trying again cannot help until the next login.
            eprintln!(
                "The running niri has no companion socket. Log in again if you just upgraded."
            );
            return Ok(ExitCode::SUCCESS);
        }
        Err(err) => return Err(err.into()),
    };
    Ok(match Companion::new(stream, theme).run()? {
        End::Replaced => ExitCode::SUCCESS,
        End::Lost => {
            eprintln!("niri closed the connection.");
            ExitCode::FAILURE
        }
    })
}

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let args: Vec<_> = args.iter().map(String::as_str).collect();
    let result = match parse(&args) {
        Some(Command::Run(theme)) => run(theme),
        Some(Command::Choose(size)) => {
            settings::choose(size).map(|()| ExitCode::SUCCESS)
        }
        None => {
            eprintln!("{USAGE}");
            Ok(ExitCode::from(2))
        }
    };
    result.unwrap_or_else(|err| {
        eprintln!("mewstep: {err}");
        ExitCode::FAILURE
    })
}
