//! The commands: they combine the configuration, the database and the UI.

use std::path::Path;

use crate::config::{Config, Mode};
use crate::db::{pick, Database, Directory};
use crate::ui::Ui;
use crate::search::{find_dirs, fuzzy_matches, Found};
use crate::utils::{
    canonical_dir, contains, copy_to_clipboard, fail, get_home_dir, git_root, is_inside,
    network_mounts, write_dir,
};


pub(crate) struct App {
    config: Config,
    ui: Ui,
    db: Database,
    /// Mount points whose directories are left out (network mounts, unless
    /// `-n` is given).
    left_out: Vec<String>,
}


impl App {
    pub(crate) fn new(config: Config, db: Database, with_network: bool) -> App {
        let left_out = if with_network { Vec::new() } else { network_mounts() };
        App { ui: Ui::new(config.clone()), config, db, left_out }
    }


    fn left_out(&self, dir_name: &str) -> bool {
        self.left_out.iter().any(|mount| is_inside(dir_name, mount))
    }


    /// Age the database and write it to disk.
    pub(crate) fn save(&mut self) {
        self.db.age(self.config.max_age as f64);
        self.db.save(&self.config.database_path);
    }


    pub(crate) fn show_database_path(&self) {
        println!("{}", self.config.database_path);
    }


    /// Existing directories that match, best score first.
    fn existing(&self, patterns: &[String]) -> Vec<Directory> {
        let mut dirs = self.db.matching(patterns);
        // Checked first: on network mounts, existence checks are slow
        dirs.retain(|dir| !self.left_out(&dir.name));
        dirs.retain(|dir| Path::new(&dir.name).exists());
        dirs
    }


    /// Tell the shell to cd to `dir_name` and register the visit.
    fn direct_cd(&mut self, dir_name: String) {
        let ignored = self.config.ignore.iter().any(|dir| is_inside(&dir_name, dir));
        if !ignored {
            self.db.insert(&dir_name);
        }
        write_dir(dir_name);
    }


    /// The directory of the alias `patterns` (a single word), if it is one.
    /// An alias whose directory does not exist anymore is an error.
    fn alias_dir(&self, patterns: &[String]) -> Option<String> {
        let name = match patterns {
            [name] => name,
            _ => return None,
        };
        let dir = self.db.aliased(name)?;
        if !Path::new(&dir).is_dir() {
            fail(&format!("the directory of alias '{}' does not exist: {}", name, dir));
        }
        Some(dir)
    }


    /// An alias goes to its directory; otherwise, `patterns[0]` is tried as
    /// a directory, and otherwise all the patterns are used as substrings.
    /// `forced` overrides the configured substring mode.
    pub(crate) fn do_cd(&mut self, patterns: &[String], forced: Option<Mode>) {
        let first = match patterns.first() {
            Some(first) => first.as_str(),
            None => fail("no directory or substring provided"),
        };
        if let Some(dir) = self.alias_dir(patterns) {
            self.direct_cd(dir);
            return;
        }

        // If it is a dir AND exists in the FS, cd to it (adding it to the table)
        if let Some(dir) = canonical_dir(first) {
            self.direct_cd(dir);
            return;
        }
        let mode = forced.unwrap_or(self.config.substring);
        self.cd_by_substrings(patterns, mode, None);
    }


    /// `-c`: like substrings, but only inside the current git repository.
    pub(crate) fn cd_in_project(&mut self, patterns: &[String]) {
        match canonical_dir(".").and_then(|current| git_root(&current)) {
            Some(root) => self.cd_by_substrings(patterns, self.config.substring, Some(&root)),
            None => fail("not in a git repository"),
        }
    }


    /// The existing directories in the database that match (best score
    /// first), only the ones inside `project` if given.
    fn visited(&self, patterns: &[String], project: Option<&str>) -> Vec<Directory> {
        let mut dirs = self.existing(patterns);
        if let Some(root) = project {
            dirs.retain(|dir| is_inside(&dir.name, root));
        }
        dirs
    }


    fn cd_by_substrings(&mut self, patterns: &[String], mode: Mode, project: Option<&str>) {
        let mut dirs = self.visited(patterns, project);
        // Going to the current directory would do nothing, unless it is the
        // only match
        if dirs.len() > 1 {
            if let Some(current) = canonical_dir(".") {
                dirs.retain(|dir| dir.name != current);
            }
        }
        if dirs.is_empty() {
            // The results are guesses, so the user always chooses
            let guesses = self.guesses(patterns, project);
            if let Some(dir) = self.ui.select_dir(&guesses) {
                self.direct_cd(dir);
            }
            return;
        }
        let selected = if mode == Mode::Select && dirs.len() > 1 {
            // Interactively select among all the dirs that match
            self.ui.select_dir(&dirs)
        } else {
            pick(&dirs, patterns, mode).map(|dir| dir.name.clone())
        };
        match selected {
            Some(dir) => self.direct_cd(dir),
            None => self.ui.show_message("No matching directories"),
        }
    }


    /// Where the disk search starts: `project`, or the home directory and,
    /// only a few levels deep, the `search` option (except the directories
    /// that are inside or contain ~, or are left out).
    fn search_roots(&self, project: Option<&str>) -> (Vec<String>, Vec<String>) {
        if let Some(project) = project {
            return (vec![project.to_string()], Vec::new());
        }
        let home = get_home_dir().trim_end_matches('/').to_string();
        let shallow = self
            .config
            .search
            .iter()
            .filter(|dir| !is_inside(dir, &home) && !is_inside(&home, dir) && !self.left_out(dir))
            .cloned()
            .collect();
        (vec![home], shallow)
    }


    /// For when no directory in the database matches: the directories under
    /// the home directory and the `search` option (or `project`) that match
    /// or, if there are none,
    /// the ones that match fuzzily, the ones in the database (best score
    /// first) before the rest.
    fn guesses(&self, patterns: &[String], project: Option<&str>) -> Vec<Directory> {
        let mut skip = self.config.skip.clone();
        skip.extend(self.left_out.iter().cloned());
        let (roots, shallow) = self.search_roots(project);
        match find_dirs(&roots, &shallow, patterns, &skip) {
            Found::Exact(found) => found.into_iter().map(Directory::unvisited).collect(),
            Found::Fuzzy(found) => {
                let mut dirs = self.visited(&[], project);
                dirs.retain(|dir| fuzzy_matches(&dir.name, patterns));
                for name in found {
                    if !dirs.iter().any(|dir| dir.name == name) {
                        dirs.push(Directory::unvisited(name));
                    }
                }
                dirs
            }
        }
    }


    /// The directory of the alias `patterns` or, otherwise, the best match.
    fn best_match(&self, patterns: &[String]) -> String {
        if let Some(dir) = self.alias_dir(patterns) {
            return dir;
        }
        match self.existing(patterns).into_iter().next() {
            Some(dir) => dir.name,
            None => fail("no matching directory"),
        }
    }


    /// `--path`: print the best match, for other commands (e.g.
    /// `cp file (cz --path data)`).
    pub(crate) fn print_path(&self, patterns: &[String]) {
        println!("{}", self.best_match(patterns));
    }


    /// `-y`: copy the current directory (or the best match) to the
    /// clipboard.
    pub(crate) fn copy_path(&self, patterns: &[String]) {
        let dir = if patterns.is_empty() {
            match canonical_dir(".") {
                Some(current) => current,
                None => fail("cannot access the current directory"),
            }
        } else {
            self.best_match(patterns)
        };
        copy_to_clipboard(&dir);
        self.ui.show_message(&format!("Copied {}", self.ui.display_path(&dir)));
    }


    /// `-a NAME [DIRECTORY]`: give the alias `name` to `dir` (by default, the
    /// current directory).
    pub(crate) fn add_alias(&mut self, name: &str, dir: Option<&str>) {
        let dir = match canonical_dir(dir.unwrap_or(".")) {
            Some(dir) => dir,
            None => fail(&format!("not a directory: {}", dir.unwrap_or("."))),
        };
        if self.config.ignore.iter().any(|ignored| is_inside(&dir, ignored)) {
            fail(&format!("{} is ignored (see the 'ignore' option)", dir));
        }
        let previous = self.db.set_alias(name, &dir);
        let mut message = format!("Alias '{}': {}", name, self.ui.display_path(&dir));
        if let Some(previous) = previous.filter(|previous| *previous != dir) {
            message.push_str(&format!(" (before: {})", self.ui.display_path(&previous)));
        }
        self.ui.show_message(&message);
    }


    /// `-a`
    pub(crate) fn list_aliases(&self) {
        self.ui.list_aliases(&self.db.aliases());
    }


    /// `-g [NAME]`: the aliases whose name matches `name` fuzzily (see
    /// `fuzzy_matches`), shortest name first, or all of them, best score
    /// first. Several are listed to choose.
    pub(crate) fn go_to_alias(&mut self, name: Option<&str>) {
        let mut dirs = self.db.aliased_dirs();
        dirs.retain(|dir| Path::new(&dir.name).is_dir());
        if let Some(name) = name {
            let alias = |dir: &Directory| dir.alias.clone().unwrap_or_default();
            dirs.retain(|dir| fuzzy_matches(&alias(dir), &[name.to_string()]));
            // Stable: equal lengths keep the best score first
            dirs.sort_by_key(|dir| alias(dir).chars().count());
        }
        let selected = match dirs.len() {
            0 => {
                self.ui.show_message("No matching aliases");
                return;
            }
            1 => Some(dirs[0].name.clone()),
            _ => self.ui.select_dir(&dirs),
        };
        if let Some(dir) = selected {
            self.direct_cd(dir);
        }
    }


    /// `--unalias NAME`
    pub(crate) fn remove_alias(&mut self, name: &str) {
        match self.db.remove_alias(name) {
            Some(_) => self.ui.show_message(&format!("Removed alias '{}'", name)),
            None => fail(&format!("no alias '{}'", name)),
        }
    }


    /// `-p`: choose among the git repositories of the visited directories
    /// (that match), ranked by the sum of the scores of the visited
    /// directories inside them.
    pub(crate) fn go_to_project(&mut self, patterns: &[String]) {
        let mut projects: Vec<Directory> = Vec::new();
        for dir in self.existing(&[]) {
            let root = match git_root(&dir.name) {
                Some(root) => root,
                None => continue,
            };
            match projects.iter_mut().find(|project| project.name == root) {
                Some(project) => project.score += dir.score,
                None => projects.push(Directory { score: dir.score, ..Directory::unvisited(root) }),
            }
        }
        projects.retain(|project| patterns.iter().all(|p| contains(&project.name, p)));
        projects.sort_by(|a, b| b.score.total_cmp(&a.score));
        let selected = if projects.len() == 1 {
            Some(projects[0].name.clone())
        } else {
            self.ui.select_dir(&projects)
        };
        if let Some(dir) = selected {
            self.direct_cd(dir);
        }
    }


    /// `-f`: always list the matching directories.
    pub(crate) fn list_matching_dirs(&mut self, patterns: &[String]) {
        let dirs = self.existing(patterns);
        if let Some(dir_name) = self.ui.select_dir(&dirs) {
            self.direct_cd(dir_name);
        }
    }


    /// No arguments: choose among all the directories.
    pub(crate) fn interactive_cd(&mut self) {
        self.list_matching_dirs(&[]);
    }


    pub(crate) fn remove_dirs(&mut self, patterns: &[String]) {
        let dirs = self.existing(patterns);
        if dirs.is_empty() {
            self.ui.show_message("No matching directories");
            return;
        }
        for dir_name in self.ui.select_dirs(&dirs) {
            self.db.remove(&dir_name);
        }
        self.ui.show_message("Removed directories");
    }


    /// `-u [SUBSTRING]`: the closest parent directory whose name contains
    /// `pattern` or, without it, that is the root of a git repository.
    pub(crate) fn go_up(&mut self, pattern: Option<&str>) {
        let current = match canonical_dir(".") {
            Some(current) => current,
            None => fail("cannot access the current directory"),
        };
        let found = Path::new(&current).ancestors().skip(1).find(|dir| match pattern {
            Some(pattern) => match dir.file_name() {
                Some(name) => contains(&name.to_string_lossy(), pattern),
                None => false,
            },
            None => dir.join(".git").exists(),
        });
        match found.and_then(|dir| dir.to_str()) {
            Some(dir) => self.direct_cd(dir.to_string()),
            None => self.ui.show_message("No matching directories"),
        }
    }


    /// `-s`: the directories with their scores and visits, best first.
    pub(crate) fn show_scores(&self) {
        self.ui.list_scores(&self.existing(&[]));
    }


    /// `-l [NUMBER]`
    pub(crate) fn list_existent(&self, max_num: Option<usize>) {
        self.ui.list_dirs(&self.existing(&[]), max_num.unwrap_or(0));
    }


    /// Remove the directories that do not exist.
    pub(crate) fn sync_dirs(&mut self) {
        self.db.retain(|dir| Path::new(&dir.name).exists());
    }


    /// The `n`-th most recently accessed directory that still exists.
    fn nth_recent(&self, n: usize) -> Option<String> {
        self.db
            .by_recency()
            .into_iter()
            .filter(|dir| !self.left_out(dir) && Path::new(dir).is_dir())
            .nth(n)
    }


    /// `=`: the most recently accessed directory.
    pub(crate) fn go_to_last(&mut self) {
        match self.nth_recent(0) {
            Some(dir) => self.direct_cd(dir),
            None => self.ui.show_message("No matching directories"),
        }
    }


    /// `-`: the directory accessed before the last one.
    pub(crate) fn go_to_previous(&mut self) {
        match self.nth_recent(1) {
            Some(dir) => self.direct_cd(dir),
            None => self.ui.show_message("No matching directories"),
        }
    }
}
