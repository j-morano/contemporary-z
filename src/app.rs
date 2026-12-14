//! The commands: they combine the configuration, the database and the UI.

use std::path::Path;

use crate::config::{Config, Mode};
use crate::db::{pick, Database, Directory};
use crate::ui::Ui;
use crate::search::{find_dirs, fuzzy_matches, Found};
use crate::utils::{canonical_dir, contains, get_home_dir, write_dir};


pub(crate) struct App {
    config: Config,
    ui: Ui,
    db: Database,
}


impl App {
    pub(crate) fn new(config: Config, db: Database) -> App {
        App { ui: Ui::new(config.clone()), config, db }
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
        dirs.retain(|dir| Path::new(&dir.name).exists());
        dirs
    }


    /// Tell the shell to cd to `dir_name` and register the visit.
    fn direct_cd(&mut self, dir_name: String) {
        let ignored = self
            .config
            .ignore
            .iter()
            .any(|dir| dir_name == *dir || dir_name.starts_with(&format!("{}/", dir)));
        if !ignored {
            self.db.insert(&dir_name);
        }
        write_dir(dir_name);
    }


    /// `patterns[0]` is tried as a directory, and otherwise all the patterns
    /// are used as substrings. `forced` overrides the configured
    /// substring mode.
    pub(crate) fn do_cd(&mut self, patterns: &[String], forced: Option<Mode>) {
        let first = match patterns.first() {
            Some(first) => first.as_str(),
            None => self.ui.show_error("No directory or substring provided", ""),
        };

        // If it is a dir AND exists in the FS, cd to it (adding it to the table)
        if let Some(dir) = canonical_dir(first) {
            self.direct_cd(dir);
            return;
        }
        let mode = forced.unwrap_or(self.config.substring);
        self.cd_by_substrings(patterns, mode);
    }


    fn cd_by_substrings(&mut self, patterns: &[String], mode: Mode) {
        let mut dirs = self.existing(patterns);
        // Going to the current directory would do nothing, unless it is the
        // only match
        if dirs.len() > 1 {
            if let Some(current) = canonical_dir(".") {
                dirs.retain(|dir| dir.name != current);
            }
        }
        if dirs.is_empty() {
            // The results are guesses, so the user always chooses
            let guesses = self.guesses(patterns);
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
            None => self.ui.show_message("No dirs"),
        }
    }


    /// For when no directory in the database matches: the directories under
    /// the home directory that match or, if there are none, the ones that
    /// match fuzzily, the ones in the database (best score first) before the
    /// rest.
    fn guesses(&self, patterns: &[String]) -> Vec<Directory> {
        let home = get_home_dir();
        match find_dirs(home.trim_end_matches('/'), patterns, &self.config.skip) {
            Found::Exact(found) => found.into_iter().map(Directory::unvisited).collect(),
            Found::Fuzzy(found) => {
                let mut dirs = self.existing(&[]);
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


    /// `--complete`: the matching directories (best score first), one per
    /// line, for the tab completion of the shell.
    pub(crate) fn complete(&self, patterns: &[String]) {
        for dir in self.existing(patterns) {
            println!("{}", dir.name);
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
            self.ui.show_message("No dirs");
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
            None => self.ui.show_error("Cannot access the current directory", ""),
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
            None => self.ui.show_message("No dirs"),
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
        self.db.by_recency().into_iter().filter(|dir| Path::new(dir).is_dir()).nth(n)
    }


    /// `=`: the most recently accessed directory.
    pub(crate) fn go_to_last(&mut self) {
        match self.nth_recent(0) {
            Some(dir) => self.direct_cd(dir),
            None => self.ui.show_message("No dirs"),
        }
    }


    /// `-`: the directory accessed before the last one.
    pub(crate) fn go_to_previous(&mut self) {
        match self.nth_recent(1) {
            Some(dir) => self.direct_cd(dir),
            None => self.ui.show_message("No dirs"),
        }
    }
}
