//! The configuration file (`~/.config/contemporary-z/cz.conf`).

use std::fs;

use crate::utils::get_home_dir;


#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Theme {
    Dark,
    Bright,
}



/// How to choose among the directories that match the given substring(s).
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Mode {
    /// Directory with the shortest path.
    Shortest,
    /// Directory with the highest score (most 'frecent').
    Score,
    /// Best-scored directory whose basename matches.
    Basename,
    /// Show a selection list (config value: `none`).
    Select,
}



#[derive(Clone, PartialEq, Debug)]
pub(crate) struct Config {
    pub(crate) theme: Theme,
    pub(crate) compact_paths: bool,
    pub(crate) max_results: usize,
    pub(crate) database_path: String,
    pub(crate) substring: Mode,
    /// Limit of the sum of all the visit counters (see `Database::age`).
    pub(crate) max_age: usize,
    /// Directories (absolute paths, see `paths`) searched besides the home
    /// directory when the database has no matches.
    pub(crate) search: Vec<String>,
    /// Directories (absolute paths, see `paths`) that the search of the disk
    /// skips.
    pub(crate) skip: Vec<String>,
    /// Directories (absolute paths, see `paths`) that are never added to the
    /// database, with their subdirectories.
    pub(crate) ignore: Vec<String>,
}

fn expand_home(path: &str) -> String {
    path.replace("$HOME", &get_home_dir())
}

/// The paths separated by spaces in `value`, made absolute: relative paths
/// are relative to the home directory.
fn paths(value: &str) -> Vec<String> {
    let home = get_home_dir();
    value
        .split_whitespace()
        .map(|path| match path.strip_prefix('/') {
            Some(path) => format!("/{}", path.trim_end_matches('/')),
            None => format!("{}/{}", home.trim_end_matches('/'), path.trim_end_matches('/')),
        })
        .collect()
}

impl Default for Config {
    /// Must match the default config shown in the help (checked by a test).
    fn default() -> Config {
        Config {
            theme: Theme::Dark,
            compact_paths: true,
            max_results: 9,
            database_path: expand_home("$HOME/.local/share/contemporary-z/directories.dir"),
            substring: Mode::Score,
            max_age: 10000,
            search: Vec::new(),
            skip: Vec::new(),
            ignore: Vec::new(),
        }
    }
}

impl Config {
    /// Set one option. Unknown options are ignored (forward compatibility);
    /// an invalid value is an error and leaves the option unchanged.
    fn set(&mut self, option: &str, value: &str) -> Result<(), ()> {
        match option {
            "theme" => {
                self.theme = match value {
                    "dark" => Theme::Dark,
                    "bright" => Theme::Bright,
                    _ => return Err(()),
                }
            }
            "compact_paths" => self.compact_paths = value.parse().map_err(|_| ())?,
            "max_results" => {
                // Zero would break pagination
                let n: usize = value.parse().map_err(|_| ())?;
                if n == 0 {
                    return Err(());
                }
                self.max_results = n;
            }
            "max_age" => {
                let n: usize = value.parse().map_err(|_| ())?;
                if n == 0 {
                    return Err(());
                }
                self.max_age = n;
            }
            "database_path" => self.database_path = expand_home(value),
            "search" => self.search = paths(value),
            "skip" => self.skip = paths(value),
            "ignore" => self.ignore = paths(value),
            "substring" => {
                self.substring = match value {
                    "shortest" => Mode::Shortest,
                    "score" => Mode::Score,
                    "basename" => Mode::Basename,
                    "none" => Mode::Select,
                    _ => return Err(()),
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// The user's configuration file, or the defaults if there is none.
    pub(crate) fn load() -> Config {
        let path = format!("{}/.config/contemporary-z/cz.conf", get_home_dir());
        match fs::read_to_string(path) {
            Ok(contents) => Config::parse(&contents),
            Err(_) => Config::default(),
        }
    }

    /// Defaults overridden by the options in `config_string`. Invalid values
    /// are reported and replaced by the default.
    fn parse(config_string: &str) -> Config {
        let mut config = Config::default();
        for (option, value) in parse_config(config_string) {
            if config.set(&option, &value).is_err() {
                eprintln!("cz: invalid value for config option '{}', using default", option);
            }
        }
        config
    }
}


fn parse_config(config_string: &str) -> Vec<(String, String)> {
    /* File format (see the default config in the help):
     * option = value
     * Lines starting with '#' and malformed lines are ignored.
     */
    let mut option_values = Vec::new();
    for config_option in config_string.lines() {
        let config_option = config_option.trim();
        if config_option.is_empty() || config_option.starts_with('#') {
            continue;
        }
        if let Some((option, value)) = config_option.split_once('=') {
            option_values.push((option.trim().to_string(), value.trim().to_string()));
        }
    }
    option_values
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::strings::HELP;

    /// The default config shown in the help.
    fn default_config_text() -> &'static str {
        let start = HELP.find("cz.conf\n").unwrap() + "cz.conf\n".len();
        let end = start + HELP[start..].find("---").unwrap();
        &HELP[start..end]
    }

    #[test]
    fn config_skips_comments_and_bad_lines() {
        let opts = parse_config("# comment\n\ntheme = bright\nnonsense\nmax_results=5\n");
        assert_eq!(
            opts,
            vec![
                ("theme".to_string(), "bright".to_string()),
                ("max_results".to_string(), "5".to_string()),
            ]
        );
    }

    #[test]
    fn config_default_matches_default_config_text() {
        assert_eq!(Config::parse(default_config_text()), Config::default());
    }

    #[test]
    fn config_user_values_override_defaults() {
        let c = Config::parse("theme = bright\nmax_results = 4\nsubstring = none");
        assert_eq!(c.theme, Theme::Bright);
        assert_eq!(c.max_results, 4);
        assert_eq!(c.max_age, 10000);
        assert_eq!(c.substring, Mode::Select);
        // Not set by the user: default
        assert!(c.compact_paths);
    }

    #[test]
    fn config_invalid_values_fall_back_to_default() {
        let c = Config::parse(
            "max_results = abc\ncompact_paths = maybe\nsubstring = nope\nmax_results = 0\nmax_age = 0"
        );
        assert_eq!(c, Config::default());
    }

    #[test]
    fn config_expands_home_in_database_path() {
        let c = Config::parse("database_path = $HOME/db/x.dir");
        assert_eq!(c.database_path, format!("{}/db/x.dir", get_home_dir()));
    }

    #[test]
    fn config_makes_search_skip_and_ignore_paths_absolute() {
        let c = Config::parse("skip = SW  Downloads/old/ /mnt/\nignore = /tmp\nsearch = /mnt/data/");
        let home = get_home_dir();
        assert_eq!(c.skip, vec![format!("{}/SW", home), format!("{}/Downloads/old", home), "/mnt".to_string()]);
        assert_eq!(c.ignore, vec!["/tmp".to_string()]);
        assert_eq!(c.search, vec!["/mnt/data".to_string()]);
    }

    #[test]
    fn config_ignores_unknown_options() {
        assert_eq!(Config::parse("future_option = 1"), Config::default());
    }
}
