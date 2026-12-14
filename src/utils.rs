use std::fs;
use std::env;
use std::thread;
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
    fs::write(path_file(), path).unwrap_or_else(
        |e| panic!("Could not write to {}: {}", path_file(), e)
    );
}


/// Directories that are never searched: they are full of directories that
/// nobody jumps to.
const SKIPPED: [&str; 4] = ["node_modules", "target", "__pycache__", "venv"];


/// Directories under `root` (neither hidden, skipped nor reached through
/// symlinks) whose path contains all the `patterns`. The search goes level by
/// level and stops at the first level with matches, which are returned
/// shortest path first. If there are no such directories, the directories
/// that match fuzzily (see `fuzzy_matches`) are returned, shortest basename
/// first.
pub(crate) fn find_dirs(root: &str, patterns: &[String]) -> Vec<String> {
    let mut fuzzy = Vec::new();
    let threads = thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
    let mut level = vec![root.to_string()];
    while !level.is_empty() {
        // Each thread reads the subdirectories of a part of the level
        let part_size = level.len().div_ceil(threads);
        let next: Vec<String> = thread::scope(|scope| {
            let handles: Vec<_> = level
                .chunks(part_size)
                .map(|part| scope.spawn(move || subdirs(part)))
                .collect();
            handles.into_iter().flat_map(|handle| handle.join().unwrap()).collect()
        });
        let mut found: Vec<String> = next
            .iter()
            .filter(|dir| patterns.iter().all(|p| dir.contains(p.as_str())))
            .cloned()
            .collect();
        if !found.is_empty() {
            found.sort_by_key(|dir| (dir.len(), dir.clone()));
            return found;
        }
        fuzzy.extend(next.iter().filter(|dir| fuzzy_matches(dir, patterns)).cloned());
        level = next;
    }
    fuzzy.sort_by_key(|dir| (basename(dir).len(), dir.len(), dir.clone()));
    fuzzy
}


/// Whether, ignoring case and accents, the basename of `path` contains the
/// letters of the last pattern in the same order (e.g. "cntz" in
/// "contemporary-z"), and `path` contains the other patterns.
fn fuzzy_matches(path: &str, patterns: &[String]) -> bool {
    let (last, others) = match patterns.split_last() {
        Some(split) => split,
        None => return false,
    };
    let path = simplify(path);
    let mut letters = basename(&path).chars();
    // Each letter of `last` is searched after the previous one
    simplify(last).chars().all(|c| letters.any(|letter| letter == c))
        && others.iter().all(|p| path.contains(&simplify(p)))
}


/// `text` in lowercase and without accents.
fn simplify(text: &str) -> String {
    text.to_lowercase().chars().map(without_accent).collect()
}


fn without_accent(c: char) -> char {
    match c {
        'á' | 'à' | 'â' | 'ä' | 'ã' | 'å' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ó' | 'ò' | 'ô' | 'ö' | 'õ' => 'o',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'ý' | 'ÿ' => 'y',
        'ñ' => 'n',
        'ç' => 'c',
        _ => c,
    }
}


/// The part of `path` after the last '/'.
fn basename(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}


/// The subdirectories of `dirs` that `find_dirs` searches.
fn subdirs(dirs: &[String]) -> Vec<String> {
    let mut subdirs = Vec::new();
    for dir in dirs {
        let entries = match fs::read_dir(dir) {
            Ok(entries) => entries,
            Err(_) => continue,
        };
        for entry in entries.flatten() {
            if !entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                continue;
            }
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with('.') || SKIPPED.contains(&name.as_str()) {
                continue;
            }
            // Paths that are not valid UTF-8 are skipped
            if let Ok(path) = entry.path().into_os_string().into_string() {
                subdirs.push(path);
            }
        }
    }
    subdirs
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_dirs_returns_the_shallowest_matches() {
        let root = env::temp_dir().join(format!("cz_find_dirs_{}", std::process::id()));
        let root = root.to_str().unwrap().to_string();
        for dir in ["a/foo/x", "b/c/foo", "b/foobar", ".hidden/foo2", "d/e/zzz", "d/target/zzz2"] {
            fs::create_dir_all(format!("{}/{}", root, dir)).unwrap();
        }
        fs::write(format!("{}/b/foofile", root), "").unwrap();
        let patterns = |list: &[&str]| list.iter().map(|p| p.to_string()).collect::<Vec<_>>();

        let found = find_dirs(&root, &patterns(&["foo"]));
        assert_eq!(found, vec![format!("{}/a/foo", root), format!("{}/b/foobar", root)]);
        assert_eq!(find_dirs(&root, &patterns(&["/b/", "foo"])), vec![format!("{}/b/foobar", root)]);
        assert_eq!(find_dirs(&root, &patterns(&["zzz"])), vec![format!("{}/d/e/zzz", root)]);
        assert!(find_dirs(&root, &patterns(&["foo2"])).is_empty());
        assert!(find_dirs(&root, &patterns(&["zzz2"])).is_empty());
        assert!(find_dirs(&root, &patterns(&["nothing"])).is_empty());

        // Fuzzy matches, when there are no exact ones
        fs::create_dir_all(format!("{}/Work/Contemporary-Z", root)).unwrap();
        fs::create_dir_all(format!("{}/Work/notes/conntemporary-zz", root)).unwrap();
        assert_eq!(
            find_dirs(&root, &patterns(&["cntz"])),
            vec![format!("{}/Work/Contemporary-Z", root), format!("{}/Work/notes/conntemporary-zz", root)],
        );
        assert_eq!(
            find_dirs(&root, &patterns(&["notes", "cntz"])),
            vec![format!("{}/Work/notes/conntemporary-zz", root)],
        );
        assert!(find_dirs(&root, &patterns(&["ztnc"])).is_empty());
        fs::create_dir_all(format!("{}/Work/Filología", root)).unwrap();
        assert_eq!(find_dirs(&root, &patterns(&["filologia"])), vec![format!("{}/Work/Filología", root)]);
        assert_eq!(find_dirs(&root, &patterns(&["FILOLÓGÍA"])), vec![format!("{}/Work/Filología", root)]);

        fs::remove_dir_all(&root).unwrap();
    }
}
