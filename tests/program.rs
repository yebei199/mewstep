// SPDX-License-Identifier: GPL-3.0-or-later
//! Exit codes decide whether the service starts the kitten again.
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

/// A runtime and state directory of its own for each test.
struct Session(PathBuf);
impl Session {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir()
            .join(format!("mewstep-{name}-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
    fn mewstep(&self, args: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_mewstep"));
        command
            .args(args)
            .env("NIRI_SOCKET", self.0.join("niri.sock"))
            .env("XDG_STATE_HOME", &self.0)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        command
    }
    /// Run to the end against a niri that shows one picture and then says `last`.
    fn meet(&self, args: &[&str], last: &str) -> Output {
        let socket = self.0.join("niri.companion");
        let niri = UnixListener::bind(&socket).unwrap();
        let kitten = self.mewstep(args).spawn().unwrap();
        let mut stream = BufReader::new(niri.accept().unwrap().0);
        stream
            .get_mut()
            .write_all(
                b"{\"look\": {\"visible\": true}}\n\
                  {\"motion\": {\"x\": 9, \"y\": 9}}\n",
            )
            .unwrap();
        let mut header = String::new();
        stream.read_line(&mut header).unwrap();
        assert!(header.contains("image"), "{header}");
        stream.get_mut().write_all(last.as_bytes()).unwrap();
        drop(stream);
        fs::remove_file(socket).unwrap();
        kitten.wait_with_output().unwrap()
    }
}
impl Drop for Session {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn says(output: &Output, code: i32, text: &str) {
    let heard = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(code), "{heard}");
    assert!(heard.contains(text), "{heard}");
}

#[test]
fn only_a_lost_connection_asks_for_a_restart() {
    let session = Session::new("ends");
    let theme = Path::new(env!("CARGO_MANIFEST_DIR")).join("theme/kitten.json");
    let bye = "{\"bye\": {\"reason\": \"replaced\"}}\n";
    says(&session.meet(&["run"], bye), 0, "");
    says(&session.meet(&["run", theme.to_str().unwrap()], bye), 0, "");
    says(&session.meet(&["run"], ""), 1, "closed the connection");
    // A niri without the socket stays that way until the next login.
    let output = session.mewstep(&["run"]).output().unwrap();
    says(&output, 0, "no companion socket");
}

#[test]
fn mistakes_are_named() {
    let session = Session::new("mistakes");
    let output = |args: &[&str]| session.mewstep(args).output().unwrap();
    says(&output(&["dog"]), 2, "Usage");
    says(&output(&["run", "/nowhere.json"]), 1, "No such file");
    let homeless = session.mewstep(&["run"]).env_remove("NIRI_SOCKET").output();
    says(&homeless.unwrap(), 1, "NIRI_SOCKET is not set");
}

#[test]
fn a_size_is_remembered() {
    let session = Session::new("size");
    let file = session.0.join("mewstep/size");
    for (choice, content) in [("system", "0\n"), ("128", "128\n")] {
        says(&session.mewstep(&[choice]).output().unwrap(), 0, "");
        assert_eq!(fs::read_to_string(&file).unwrap(), content);
    }
    says(&session.mewstep(&["cat"]).output().unwrap(), 0, "");
    assert!(!file.exists());
}
