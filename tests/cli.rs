//! End-to-end tests: they run the `cz` binary in a temporary home directory
//! (with its own configuration and database) and check where it tells the
//! shell to go, what it prints and its exit status.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};


/// A temporary home directory, removed at the end of the test.
struct Home {
    path: PathBuf,
}


/// What a run of `cz` did.
struct Run {
    /// The directory that the shell would `cd` to ("" for none).
    cd: String,
    stdout: String,
    stderr: String,
    code: i32,
}


impl Home {
    fn new(test: &str, config: &str) -> Home {
        let path = std::env::temp_dir().join(format!("cz_test_{}_{}", test, std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(path.join(".config/contemporary-z")).unwrap();
        fs::create_dir_all(path.join(".cwd")).unwrap();
        fs::write(path.join(".config/contemporary-z/cz.conf"), config).unwrap();
        // cz works with canonical paths (e.g. without symlinks)
        Home { path: fs::canonicalize(path).unwrap() }
    }

    /// Create `relative` (e.g. "a/b") and return its absolute path.
    fn dir(&self, relative: &str) -> String {
        let path = self.path.join(relative);
        fs::create_dir_all(&path).unwrap();
        path.to_str().unwrap().to_string()
    }

    fn database(&self) -> String {
        fs::read_to_string(self.path.join(".local/share/contemporary-z/directories.dir"))
            .unwrap_or_default()
    }

    /// Run `cz args` in `cwd`, typing `input` at the prompts.
    fn run_in(&self, cwd: &str, args: &[&str], input: &str) -> Run {
        self.run_with(cwd, args, input, &[])
    }

    /// Like `run_in`, with the environment variables `vars`.
    fn run_with(&self, cwd: &str, args: &[&str], input: &str, vars: &[(&str, String)]) -> Run {
        let path_file = self.path.join("cz_path");
        let _ = fs::remove_file(&path_file);
        let mut child = Command::new(env!("CARGO_BIN_EXE_cz"))
            .args(args)
            .current_dir(cwd)
            .env("HOME", &self.path)
            .env("CZ_PATH_FILE", &path_file)
            .envs(vars.iter().map(|(name, value)| (name, value)))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        // cz may exit without reading the input
        let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
        let output = child.wait_with_output().unwrap();
        Run {
            cd: fs::read_to_string(&path_file).unwrap_or_default(),
            stdout: String::from_utf8_lossy(&output.stdout).to_string(),
            stderr: String::from_utf8_lossy(&output.stderr).to_string(),
            code: output.status.code().unwrap_or(-1),
        }
    }

    /// Run `script` in `shell` (in the same empty directory as `run`, with the
    /// `cz` being tested in `PATH`), and return its output, or `None` if the
    /// shell is not installed.
    fn shell(&self, shell: &str, script: &str) -> Option<String> {
        let bin_dir = Path::new(env!("CARGO_BIN_EXE_cz")).parent().unwrap();
        let path = format!("{}:{}", bin_dir.display(), std::env::var("PATH").unwrap_or_default());
        let mut command = Command::new(shell);
        if shell == "fish" {
            command.arg("--no-config");
        }
        let output = command
            .args(["-c", script])
            .current_dir(self.path.join(".cwd"))
            .env("HOME", &self.path)
            .env("PATH", path)
            .output()
            .ok()?;
        Some(String::from_utf8_lossy(&output.stdout).to_string())
    }

    /// Run `cz args` in an empty directory, so that substrings are not taken
    /// as relative paths (it is hidden, so the search skips it).
    fn run(&self, args: &[&str], input: &str) -> Run {
        self.run_in(self.path.join(".cwd").to_str().unwrap(), args, input)
    }
}


impl Drop for Home {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}


#[test]
fn visited_directories_are_found_by_substrings() {
    let home = Home::new("visited", "");
    let alpha = home.dir("Projects/alpha");
    assert_eq!(home.run(&[&alpha], "").cd, alpha);
    assert_eq!(home.run(&["alph"], "").cd, alpha);
    assert_eq!(home.run(&["proj", "alph"], "").cd, alpha);
}


#[test]
fn the_best_score_wins_but_not_the_current_directory() {
    let home = Home::new("score", "");
    let one = home.dir("alpha-one");
    let two = home.dir("alpha-two");
    home.run(&[&one], "");
    home.run(&[&one], "");
    home.run(&[&two], "");
    assert_eq!(home.run(&["alpha"], "").cd, one);
    assert_eq!(home.run_in(&one, &["alpha"], "").cd, two);
    // Unless it is the only match
    assert_eq!(home.run_in(&one, &["alpha-one"], "").cd, one);
}


#[test]
fn substrings_without_uppercase_ignore_case() {
    let home = Home::new("case", "");
    let report = home.dir("Docs/Report");
    home.run(&[&report], "");
    assert_eq!(home.run(&["--path", "report"], "").stdout.trim(), report);
    let exact = home.run(&["--path", "REPORT"], "");
    assert_eq!((exact.code, exact.stderr.trim()), (1, "cz: no matching directory"));
}


#[test]
fn unvisited_directories_are_listed_closest_first() {
    let home = Home::new("unvisited", "");
    let near = home.dir("beta");
    home.dir("deep/er/beta");
    let run = home.run(&["beta"], "\n");
    // Only the matches of the shallowest level with any
    assert!(run.stdout.contains("1) ~/beta 1"), "{}", run.stdout);
    assert!(!run.stdout.contains("deep"), "{}", run.stdout);
    // Enter alone selects the first one, which is then remembered
    assert_eq!(run.cd, near);
    assert_eq!(home.run(&["beta"], "").cd, near);
}


#[test]
fn the_fuzzy_search_ignores_case_and_accents() {
    let home = Home::new("fuzzy", "");
    let filologia = home.dir("Notes/Filología");
    assert_eq!(home.run(&["flga"], "1\n").cd, filologia);
    assert_eq!(home.run(&["filologia"], "1\n").cd, filologia);
}


#[test]
fn invalid_or_no_selections_go_nowhere() {
    let home = Home::new("selection", "");
    home.dir("gamma");
    let run = home.run(&["gamma"], "");
    assert_eq!((run.cd.as_str(), run.code, run.stderr.trim()), ("", 1, "cz: no directory selected"));
    let run = home.run(&["gamma"], "7\n");
    assert_eq!((run.cd.as_str(), run.code), ("", 1));
    assert!(run.stderr.contains("invalid selection '7'"), "{}", run.stderr);
    let run = home.run(&["nothing-like-this"], "");
    assert_eq!((run.cd.as_str(), run.stdout.trim()), ("", "No matching directories"));
}


#[test]
fn projects_are_ranked_by_use() {
    let home = Home::new("projects", "");
    let alpha = home.dir("alpha");
    home.dir("alpha/.git");
    let alpha_src = home.dir("alpha/src");
    let beta = home.dir("beta");
    home.dir("beta/.git");
    let loose = home.dir("loose");
    for dir in [&alpha_src, &alpha_src, &beta, &loose, &loose, &loose] {
        home.run(&[dir], "");
    }
    let run = home.run(&["-p"], "\n");
    assert!(run.stdout.contains("1) ~/alpha 1") && run.stdout.contains("2) ~/beta 2"), "{}", run.stdout);
    assert!(!run.stdout.contains("loose"), "{}", run.stdout);
    assert_eq!(run.cd, alpha);
    // A single match goes there directly
    assert_eq!(home.run(&["-p", "bet"], "").cd, beta);
}


#[test]
fn up_and_inside_the_current_project() {
    let home = Home::new("up", "");
    let project = home.dir("project");
    home.dir("project/.git");
    let src = home.dir("project/src");
    let deep = home.dir("project/src/deep/er");
    let models = home.dir("project/models");
    let other_models = home.dir("other/models");
    home.run(&[&other_models], "");
    assert_eq!(home.run_in(&deep, &["-u"], "").cd, project);
    assert_eq!(home.run_in(&deep, &["-u", "src"], "").cd, src);
    // The visited 'models' is in another project, so -c searches the disk
    assert_eq!(home.run_in(&deep, &["-c", "models"], "\n").cd, models);
    let outside = home.run_in(&other_models, &["-c", "x"], "");
    assert_eq!((outside.code, outside.stderr.trim()), (1, "cz: not in a git repository"));
}


#[test]
fn previous_directory() {
    let home = Home::new("previous", "");
    let first = home.dir("first");
    let second = home.dir("second");
    home.run(&[&first], "");
    home.run(&[&second], "");
    assert_eq!(home.run(&["-"], "").cd, first);
}


#[test]
fn removed_directories_are_forgotten() {
    let home = Home::new("remove", "");
    let keep = home.dir("keep");
    let forget = home.dir("forget");
    home.run(&[&keep], "");
    home.run(&[&forget], "");
    home.run(&[&forget], "");
    home.run(&["-r"], "1\n");
    assert!(!home.database().contains("forget"));
    assert!(home.database().contains("keep"));
}


#[test]
fn the_search_option_adds_directories_to_search() {
    let disk = Home::new("search_disk", "");
    let home = Home::new("search", &format!("search = {}\n", disk.path.display()));
    let photos = disk.dir("photos");
    home.dir("deep/er/photos");
    disk.dir("music/rock");
    // Closest to any of the roots first
    let run = home.run(&["photos"], "\n");
    assert_eq!(run.cd, photos);
    assert!(!run.stdout.contains("deep"), "{}", run.stdout);
    assert_eq!(home.run(&["rock"], "\n").cd, disk.dir("music/rock"));
}


#[test]
fn aliases() {
    let home = Home::new("aliases", "");
    let site = home.dir("work/site");
    let other = home.dir("work/web-old");
    home.run(&[&other], "");
    let run = home.run_in(&site, &["-a", "web"], "");
    assert_eq!((run.code, run.stdout.trim()), (0, "Alias 'web': ~/work/site"));
    // Before the substring matches
    assert_eq!(home.run(&["web"], "").cd, site);
    assert_eq!(home.run(&["--path", "web"], "").stdout.trim(), site);
    // Only a whole single word is an alias
    assert_eq!(home.run(&["web", "old"], "").cd, other);
    // A name moves if reused
    let run = home.run(&["-a", "web", &other], "");
    assert!(run.stdout.contains("(before: ~/work/site)"), "{}", run.stdout);
    assert_eq!(home.run(&["-a"], "").stdout.trim(), "web  ~/work/web-old");
    // Kept in the database file
    assert!(home.database().contains("web-old\n2\n"), "{}", home.database());
    assert!(home.database().contains("\nweb\n---"), "{}", home.database());

    assert_eq!(home.run(&["--unalias", "web"], "").code, 0);
    assert_eq!(home.run(&["-a"], "").stdout.trim(), "No aliases (add one with 'z -a NAME')");
    assert_eq!(home.run(&["--unalias", "web"], "").code, 1);

    // Errors
    assert_eq!(home.run(&["-a", "a/b"], "").code, 2);
    assert_eq!(home.run(&["-a", "x", "nowhere"], "").code, 1);
    home.run(&["-a", "gone", &site], "");
    fs::remove_dir(&site).unwrap();
    let run = home.run(&["gone"], "");
    assert_eq!((run.code, run.cd.as_str()), (1, ""));
    assert!(run.stderr.contains("alias 'gone' does not exist"), "{}", run.stderr);
}


#[test]
fn go_to_aliases_by_fuzzy_name() {
    let home = Home::new("fuzzy_aliases", "");
    let web = home.dir("work/site");
    let website = home.dir("work/site2");
    let notes = home.dir("notes");
    home.run(&["-a", "web", &web], "");
    home.run(&["-a", "Website", &website], "");
    home.run(&["-a", "notes", &notes], "");
    // Only the names: "site" is in the paths, not in the names
    let run = home.run(&["-g", "site"], "");
    assert_eq!(run.cd, website);
    // Several: shortest name first, with the names in the list
    let run = home.run(&["-g", "wb"], "2\n");
    assert!(run.stdout.contains("1) ~/work/site [web] 1"), "{}", run.stdout);
    assert!(run.stdout.contains("2) ~/work/site2 [Website] 2"), "{}", run.stdout);
    assert_eq!(run.cd, website);
    // All of them
    let run = home.run(&["-g"], "\n");
    assert!(run.stdout.contains("[1/1]") && run.stdout.contains("[notes]"), "{}", run.stdout);
    let run = home.run(&["-g", "xyz"], "");
    assert_eq!((run.code, run.cd.as_str(), run.stdout.trim()), (0, "", "No matching aliases"));
}


#[test]
fn ignored_directories_are_not_recorded() {
    let home = Home::new("ignore", "ignore = scratch\n");
    let scratch = home.dir("scratch/x");
    assert_eq!(home.run(&[&scratch], "").cd, scratch);
    assert!(!home.database().contains("scratch"));
}


#[test]
fn path_does_not_change_the_database() {
    let home = Home::new("readonly", "");
    let alpha = home.dir("alpha");
    home.run(&[&alpha], "");
    let before = home.database();
    assert_eq!(home.run(&["--path", "alp"], "").stdout.trim(), alpha);
    assert_eq!(home.database(), before);
}


#[test]
fn output_is_plain_when_piped() {
    let home = Home::new("plain", "");
    let alpha = home.dir("alpha");
    home.run(&[&alpha], "");
    let list = home.run(&["-l"], "").stdout;
    assert_eq!(list.trim(), "1) ~/alpha 1");
    assert!(!home.run(&["--help"], "").stdout.contains('\x1b'));
}


#[test]
fn invalid_arguments_exit_with_2() {
    let home = Home::new("usage", "");
    let run = home.run(&["--bogus"], "");
    assert_eq!(run.code, 2);
    assert!(run.stderr.starts_with("cz: unknown option '--bogus'"), "{}", run.stderr);
    assert_eq!(home.run(&["-u", "a", "b"], "").code, 2);
}


#[test]
fn version() {
    let home = Home::new("version", "");
    let run = home.run(&["--version"], "");
    assert_eq!(run.stdout.trim(), format!("cz {}", env!("CARGO_PKG_VERSION")));
}



#[test]
fn copy_to_the_clipboard() {
    let home = Home::new("copy", "");
    let alpha = home.dir("alpha");
    home.run(&[&alpha], "");
    // A fake wl-copy that saves what it gets
    let bin = home.dir(".bin");
    let copied = home.path.join("copied");
    let script = format!("#!/bin/sh\ncat > '{}'\n", copied.display());
    fs::write(format!("{}/wl-copy", bin), script).unwrap();
    Command::new("chmod").args(["+x", &format!("{}/wl-copy", bin)]).status().unwrap();
    let vars = [
        ("PATH", format!("{}:/usr/bin:/bin", bin)),
        ("WAYLAND_DISPLAY", "wayland-test".to_string()),
    ];
    let before = home.database();

    let run = home.run_with(&alpha, &["-y"], "", &vars);
    assert_eq!((run.code, run.stdout.trim()), (0, "Copied ~/alpha"));
    assert_eq!(fs::read_to_string(&copied).unwrap(), alpha);
    fs::remove_file(&copied).unwrap();
    let cwd = home.path.join(".cwd");
    let run = home.run_with(cwd.to_str().unwrap(), &["-y", "alp"], "", &vars);
    assert_eq!(run.code, 0);
    assert_eq!(fs::read_to_string(&copied).unwrap(), alpha);
    assert_eq!(home.database(), before);

    // Without any clipboard tool
    let empty = home.dir(".empty");
    let run = home.run_with(&alpha, &["-y"], "", &[("PATH", empty)]);
    assert_eq!(run.code, 1);
    assert!(run.stderr.contains("no clipboard tool found"), "{}", run.stderr);
}

/// The shell files of the repository, as `source` commands.
fn source(files: &[&str]) -> String {
    let repo = env!("CARGO_MANIFEST_DIR");
    files.iter().map(|file| format!("source '{}/{}'; ", repo, file)).collect()
}


#[test]
fn the_shell_functions_change_the_directory() {
    let home = Home::new("shell_cd", "");
    let alpha = home.dir("alpha one");
    home.run(&[&alpha], "");
    for (shell, file) in [("bash", "z.sh"), ("fish", "z.fish")] {
        let script = format!("{}z alpha; pwd; z nothing-like-this; pwd", source(&[file]));
        match home.shell(shell, &script) {
            // The second 'z' finds nothing, so the directory does not change
            Some(output) => assert_eq!(
                output.lines().filter(|line| line.starts_with('/')).collect::<Vec<_>>(),
                vec![alpha.as_str(), alpha.as_str()],
                "{}: {}", shell, output,
            ),
            None => eprintln!("skipped: {} is not installed", shell),
        }
    }
}
