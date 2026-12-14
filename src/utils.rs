//! Small helpers: paths, environment, the file that tells the shell where
//! to `cd`, and errors.

use std::fs;
use std::env;
use std::io::{self, IsTerminal, Write};
use std::path::Path;
use std::process::{exit, Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};



/// The canonical (absolute, without symlinks) form of `path`, if it is an
/// existing directory whose path is valid UTF-8.
pub(crate) fn canonical_dir(path: &str) -> Option<String> {
    let path = fs::canonicalize(path).ok()?;
    if !path.is_dir() {
        return None;
    }
    path.into_os_string().into_string().ok()
}


pub(crate) fn get_current_seconds() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() as i64
}


pub(crate) fn get_home_dir() -> String {
    env::var("HOME").unwrap_or_default()
}


pub(crate) fn get_user() -> String {
    env::var("USER").unwrap_or_default()
}


/// Path of the file through which `cz` tells the shell function where to `cd`.
/// The shell functions (`z.sh`, `z.fish`) pass a private temporary file in
/// `CZ_PATH_FILE`; the fallback is for functions from older versions.
pub(crate) fn path_file() -> String {
    if let Ok(file) = env::var("CZ_PATH_FILE") {
        if !file.is_empty() {
            return file;
        }
    }
    match env::var("XDG_RUNTIME_DIR") {
        Ok(dir) if !dir.is_empty() => format!("{}/cz_path", dir),
        _ => format!("/tmp/cz_path_{}", env::var("USER").unwrap_or_default()),
    }
}


pub(crate) fn write_dir(path: String) {
    let file = path_file();
    if let Err(e) = fs::write(&file, path) {
        fail(&format!("cannot write {}: {}", file, e));
    }
}


/// Whether `text` contains `pattern`, ignoring case if `pattern` has no
/// uppercase letters ("smart case").
pub(crate) fn contains(text: &str, pattern: &str) -> bool {
    if pattern.chars().any(char::is_uppercase) {
        text.contains(pattern)
    } else {
        text.to_lowercase().contains(pattern)
    }
}


/// File system types of network mounts.
const NETWORK_FS: [&str; 12] = [
    "nfs", "nfs4", "cifs", "smb3", "smbfs", "fuse.sshfs", "fuse.rclone",
    "fuse.gvfsd-fuse", "davfs", "9p", "ceph", "afs",
];


/// The mount points of network file systems (from `/proc/mounts`).
pub(crate) fn network_mounts() -> Vec<String> {
    let mounts = fs::read_to_string("/proc/mounts").unwrap_or_default();
    let mut points = Vec::new();
    for line in mounts.lines() {
        // device, mount point, file system type, ...
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() > 2 && NETWORK_FS.contains(&fields[2]) {
            // Spaces are written as '\040'
            points.push(fields[1].replace("\\040", " "));
        }
    }
    points
}


/// Whether `path` is `dir` or is inside it.
pub(crate) fn is_inside(path: &str, dir: &str) -> bool {
    path == dir || path.starts_with(&format!("{}/", dir))
}


/// The closest directory, from `path` up, that is the root of a git
/// repository.
pub(crate) fn git_root(path: &str) -> Option<String> {
    let root = Path::new(path).ancestors().find(|dir| dir.join(".git").exists())?;
    root.to_str().map(String::from)
}


/// Report an error and exit with status 1.
pub(crate) fn fail(message: &str) -> ! {
    // Tell the shell not to cd (ignoring errors: this may be one of them)
    let _ = fs::write(path_file(), "");
    eprintln!("cz: {}", message);
    exit(1);
}


/// Copy `text` to the clipboard with the tool of the session: `wl-copy`
/// (Wayland), or `xclip` or `xsel` (X11).
pub(crate) fn copy_to_clipboard(text: &str) {
    let mut tools = vec![vec!["xclip", "-selection", "clipboard"], vec!["xsel", "--clipboard", "--input"]];
    if env::var_os("WAYLAND_DISPLAY").is_some() {
        tools.insert(0, vec!["wl-copy"]);
    }
    for tool in tools {
        // The tools keep running in the background to serve the clipboard,
        // so they must not keep the output of cz open
        let spawned = Command::new(tool[0])
            .args(&tool[1..])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
        let mut child = match spawned {
            Ok(child) => child,
            // Not installed: try the next one
            Err(_) => continue,
        };
        // The input is closed at the end of the statement
        let written = child.stdin.take().unwrap().write_all(text.as_bytes()).is_ok();
        if written && child.wait().is_ok_and(|status| status.success()) {
            return;
        }
        fail(&format!("{} could not copy to the clipboard", tool[0]));
    }
    fail("no clipboard tool found (install wl-clipboard or xclip)");
}


/// Whether to use colors: only in terminals, and not if the `NO_COLOR`
/// environment variable is set (see <https://no-color.org>).
pub(crate) fn colors_enabled() -> bool {
    let no_color = env::var_os("NO_COLOR").is_some_and(|value| !value.is_empty());
    io::stdout().is_terminal() && !no_color
}
