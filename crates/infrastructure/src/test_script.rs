//! Writing a stand-in program (a shell script) for tests on Unix.
//!
//! A test that writes a script with `fs::write` and then runs it can fail
//! with "Text file busy" (ETXTBSY): if another test thread forks while the
//! script is open for writing, the forked child keeps that descriptor until
//! it execs, and the kernel refuses to run a file someone holds open for
//! writing. [`write`] has a child `sh` write the file instead, so this
//! process never holds a write descriptor a fork could copy, and the file is
//! closed for good once the child has exited.

use std::io::Write as _;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::process::{Command, Stdio};

/// Write `body` to `path`, replacing what is there, and make it executable.
pub(crate) fn write(path: &Path, body: &str) {
    let mut child = Command::new("/bin/sh")
        .arg("-c")
        .arg("cat > \"$1\"")
        .arg("sh")
        .arg(path)
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    stdin.write_all(body.as_bytes()).unwrap();
    drop(stdin);
    assert!(child.wait().unwrap().success(), "could not write {}", path.display());
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
}
