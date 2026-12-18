//! The search of the disk (the home directory and the 'search' option) when
//! the database has no matches.

use std::fs;
use std::thread;

use crate::utils::{contains, is_inside};


/// Directories that are never searched: they are full of directories that
/// nobody jumps to.
const SKIPPED: [&str; 4] = ["node_modules", "target", "__pycache__", "venv"];


/// How many levels deep the `shallow` roots of `find_dirs` are searched.
pub(crate) const SHALLOW_DEPTH: usize = 3;


/// What `find_dirs` found.
pub(crate) enum Found {
    Exact(Vec<String>),
    Fuzzy(Vec<String>),
}


/// Directories under the `roots`, and up to `SHALLOW_DEPTH` levels under the
/// `shallow` roots (e.g. large disks), (neither hidden, in `SKIPPED`, in `skip` nor
/// reached through symlinks) whose path contains all the `patterns` (with
/// smart case, see `contains`). The search goes level by level and stops at
/// the first level with matches, which are returned shortest path first. If
/// there are no such directories, the directories that match fuzzily (see
/// `fuzzy_matches`) are returned, shortest basename first.
pub(crate) fn find_dirs(
    roots: &[String],
    shallow: &[String],
    patterns: &[String],
    skip: &[String],
) -> Found {
    let mut fuzzy = Vec::new();
    let threads = thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
    let mut level = [roots, shallow].concat();
    let mut depth = 0;
    while !level.is_empty() {
        // Each thread reads the subdirectories of a part of the level
        let part_size = level.len().div_ceil(threads);
        let next: Vec<String> = thread::scope(|scope| {
            let handles: Vec<_> = level
                .chunks(part_size)
                .map(|part| scope.spawn(move || subdirs(part, skip)))
                .collect();
            handles.into_iter().flat_map(|handle| handle.join().unwrap()).collect()
        });
        let mut found: Vec<String> = next
            .iter()
            .filter(|dir| patterns.iter().all(|p| contains(dir, p)))
            .cloned()
            .collect();
        if !found.is_empty() {
            found.sort_by_key(|dir| (dir.len(), dir.clone()));
            return Found::Exact(found);
        }
        fuzzy.extend(next.iter().filter(|dir| fuzzy_matches(dir, patterns)).cloned());
        level = next;
        depth += 1;
        if depth == SHALLOW_DEPTH {
            level.retain(|dir| !shallow.iter().any(|root| is_inside(dir, root)));
        }
    }
    fuzzy.sort_by_key(|dir| (basename(dir).len(), dir.len(), dir.clone()));
    Found::Fuzzy(fuzzy)
}


/// Whether, ignoring case and accents, the basename of `path` contains the
/// letters of the last pattern in the same order (e.g. "cntz" in
/// "contemporary-z"), and `path` contains the other patterns.
pub(crate) fn fuzzy_matches(path: &str, patterns: &[String]) -> bool {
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
fn subdirs(dirs: &[String], skip: &[String]) -> Vec<String> {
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
                if !skip.contains(&path) {
                    subdirs.push(path);
                }
            }
        }
    }
    subdirs
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_dirs_returns_the_shallowest_matches_or_the_fuzzy_ones() {
        let root = std::env::temp_dir().join(format!("cz_find_dirs_{}", std::process::id()));
        let root = root.to_str().unwrap().to_string();
        let dirs = [
            "a/foo/x", "b/c/foo", "b/foobar", ".hidden/foo2", "d/e/zzz", "d/target/zzz2",
            "Work/Contemporary-Z", "Work/notes/conntemporary-zz", "Work/Filología", "Old/yyy",
        ];
        for dir in dirs {
            fs::create_dir_all(format!("{}/{}", root, dir)).unwrap();
        }
        fs::write(format!("{}/b/foofile", root), "").unwrap();
        let path = |dir: &str| format!("{}/{}", root, dir);
        let skip = vec![path("Old")];
        let find = |patterns: &[&str]| {
            let patterns: Vec<String> = patterns.iter().map(|p| p.to_string()).collect();
            match find_dirs(std::slice::from_ref(&root), &[], &patterns, &skip) {
                Found::Exact(dirs) => ("exact", dirs),
                Found::Fuzzy(dirs) => ("fuzzy", dirs),
            }
        };

        assert_eq!(find(&["foo"]), ("exact", vec![path("a/foo"), path("b/foobar")]));
        assert_eq!(find(&["/b/", "foo"]), ("exact", vec![path("b/foobar")]));
        assert_eq!(find(&["zzz"]), ("exact", vec![path("d/e/zzz")]));
        // Smart case
        assert_eq!(find(&["work"]), ("exact", vec![path("Work")]));
        assert_eq!(find(&["wORK"]), ("fuzzy", vec![path("Work")]));
        // Hidden, SKIPPED and `skip`
        assert_eq!(find(&["foo2"]), ("fuzzy", vec![]));
        assert_eq!(find(&["zzz2"]), ("fuzzy", vec![]));
        assert_eq!(find(&["yyy"]), ("fuzzy", vec![]));

        // Fuzzy: case and accents are ignored
        assert_eq!(
            find(&["cntz"]),
            ("fuzzy", vec![path("Work/Contemporary-Z"), path("Work/notes/conntemporary-zz")]),
        );
        assert_eq!(find(&["notes", "cntz"]), ("fuzzy", vec![path("Work/notes/conntemporary-zz")]));
        assert_eq!(find(&["ztnc"]), ("fuzzy", vec![]));
        assert_eq!(find(&["filologia"]), ("fuzzy", vec![path("Work/Filología")]));
        // Several roots: closest to any of them first
        let found = |roots: &[String], shallow: &[String], pattern: &str| match find_dirs(roots, shallow, &[pattern.to_string()], &skip) {
            Found::Exact(dirs) => dirs,
            Found::Fuzzy(_) => vec![],
        };
        assert_eq!(found(&[path("b")], &[path("d")], "e"), [path("d/e")]);
        assert_eq!(found(&[path("b")], &[path("d")], "foo"), [path("b/foobar")]);
        // Shallow roots are only searched SHALLOW_DEPTH (3) levels deep
        fs::create_dir_all(path("Work/l1/l2/l3/l4")).unwrap();
        assert_eq!(found(&[], &[path("Work")], "l3"), [path("Work/l1/l2/l3")]);
        assert_eq!(found(&[], &[path("Work")], "l4"), Vec::<String>::new());
        assert_eq!(found(&[path("Work")], &[], "l4"), [path("Work/l1/l2/l3/l4")]);
        assert_eq!(find(&["FILOLÓGÍA"]), ("fuzzy", vec![path("Work/Filología")]));

        fs::remove_dir_all(&root).unwrap();
    }
}
