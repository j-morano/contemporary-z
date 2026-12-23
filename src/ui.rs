//! Everything that talks to the terminal: colours, messages, numbered lists
//! and the prompt.

use std::io;
use std::io::prelude::*;

use crate::config::{Config, Theme};
use crate::db::Directory;
use crate::utils::{colors_enabled, fail, get_home_dir, get_user};


// ANSI colour codes
const GREEN: u8 = 32;
const BLUE: u8 = 34;


/// `help` with colors, like the help of cargo: bold green headers (e.g.
/// 'Jumping:'), and options, commands and config options in bold cyan, with
/// their placeholders (e.g. SUBSTRING) in cyan.
pub(crate) fn colored_help(help: &str) -> String {
    let mut colored = String::new();
    for line in help.lines() {
        colored.push_str(&colored_help_line(line));
        colored.push('\n');
    }
    colored
}


fn colored_help_line(line: &str) -> String {
    // Headers: unindented lines that start with an uppercase letter
    if line.starts_with(|c: char| c.is_ascii_uppercase()) {
        if let Some((header, rest)) = line.split_once(':') {
            let rest = if header == "Usage" { colored_terms(rest) } else { rest.to_string() };
            return format!("\x1b[1;92m{}:\x1b[0m{}", header, rest);
        }
    }
    // Terms: what goes before the description (after two or more spaces) in
    // lines indented by two spaces; lines of options may have no description
    let body = match line.strip_prefix("  ") {
        Some(body) if !body.starts_with(' ') => body,
        _ => return line.to_string(),
    };
    match body.find("  ") {
        Some(end) => format!("  {}{}", colored_terms(&body[..end]), &body[end..]),
        None if body.starts_with('-') => format!("  {}", colored_terms(body)),
        None => line.to_string(),
    }
}


/// Each word of `terms` in bold cyan, or in cyan if it is a placeholder (in
/// uppercase, e.g. `[SUBSTRING...]`).
fn colored_terms(terms: &str) -> String {
    let colored: Vec<String> = terms
        .split(' ')
        .map(|word| {
            let placeholder = word.chars().any(|c| c.is_ascii_uppercase())
                && !word.chars().any(|c| c.is_ascii_lowercase());
            if word.is_empty() {
                String::new()
            } else if placeholder {
                format!("\x1b[36m{}\x1b[0m", word)
            } else {
                format!("\x1b[1;96m{}\x1b[0m", word)
            }
        })
        .collect();
    colored.join(" ")
}


pub(crate) struct Ui {
    config: Config,
    /// See `colors_enabled`.
    colors: bool,
}


/// Replace `prefix` by `replacement` only if `path` is `prefix` itself or
/// lies inside it (so `/home/jo` does not match `/home/john`).
fn replace_path_prefix(path: &str, prefix: &str, replacement: &str) -> Option<String> {
    if prefix.is_empty() {
        return None;
    }
    let rest = path.strip_prefix(prefix)?;
    if rest.is_empty() || rest.starts_with('/') {
        Some(format!("{}{}", replacement, rest))
    } else {
        None
    }
}


impl Ui {
    pub(crate) fn new(config: Config) -> Ui {
        Ui { config, colors: colors_enabled() }
    }


    /// `text` in bold and in `color` (one of the ANSI codes above; the bright
    /// theme uses their bright variants).
    fn colored(&self, color: u8, text: &str) -> String {
        if !self.colors {
            return text.to_string();
        }
        let color = if self.config.theme == Theme::Bright { color + 60 } else { color };
        format!("\x1b[1;{}m{}\x1b[0m", color, text)
    }


    fn bold(&self, text: &str) -> String {
        if !self.colors {
            return text.to_string();
        }
        format!("\x1b[1m{}\x1b[0m", text)
    }


    pub(crate) fn show_message(&self, text: &str) {
        println!("{}", self.colored(GREEN, text));
    }


    /// The line that the user types. Exits if there is no input (e.g. on
    /// Ctrl-D).
    fn prompt(&self) -> String {
        let mut line = String::new();
        print!("Number: ");
        let _ = io::stdout().flush();
        match io::stdin().read_line(&mut line) {
            Ok(0) | Err(_) => fail("no directory selected"),
            Ok(_) => line.trim().to_string(),
        }
    }


    /// `path` with '/home/<user>' replaced by '~' and '(/run)/media/<user>'
    /// by '>' (if `compact_paths` is set).
    pub(crate) fn display_path(&self, path: &str) -> String {
        if !self.config.compact_paths {
            return path.to_string();
        }
        let user = get_user();
        let prefixes = [
            (get_home_dir(), "~"),
            (format!("/run/media/{}", user), ">"),
            (format!("/media/{}", user), ">"),
        ];
        prefixes
            .iter()
            .find_map(|(prefix, replacement)| replace_path_prefix(path, prefix, replacement))
            .unwrap_or_else(|| path.to_string())
    }


    /// Print a numbered list (from 1) of `dirs`: at most `max_num` of them, or
    /// `max_results` if `max_num` is 0.
    pub(crate) fn list_dirs(&self, dirs: &[Directory], max_num: usize) {
        if dirs.is_empty() {
            self.show_message("No matching directories");
            return;
        }
        let max_results = if max_num == 0 { self.config.max_results } else { max_num };
        for (i, dir) in dirs.iter().take(max_results).enumerate() {
            let name = self.display_path(&dir.name);
            let alias = match &dir.alias {
                Some(alias) => format!("{} ", self.colored(GREEN, &format!("[{}]", alias))),
                None => String::new(),
            };
            // The number also goes at the end, close to where long paths end
            let number = (i + 1).to_string();
            println!("{}) {} {}{}", self.bold(&number), self.colored(BLUE, &name), alias, number);
        }
    }


    pub(crate) fn list_aliases(&self, aliases: &[(String, String)]) {
        if aliases.is_empty() {
            self.show_message("No aliases (add one with 'z -a NAME')");
            return;
        }
        let width = aliases.iter().map(|(alias, _)| alias.chars().count()).max().unwrap_or(0);
        for (alias, dir) in aliases {
            let alias = format!("{:width$}", alias);
            println!("{}  {}", self.bold(&alias), self.colored(BLUE, &self.display_path(dir)));
        }
    }


    /// Print `dirs` with their scores and visits.
    pub(crate) fn list_scores(&self, dirs: &[Directory]) {
        if dirs.is_empty() {
            self.show_message("No matching directories");
            return;
        }
        println!("{}", self.bold(&format!("{:>10} {:>7}  directory", "score", "visits")));
        for dir in dirs {
            let name = self.display_path(&dir.name);
            println!("{:>10.0} {:>7.1}  {}", dir.score, dir.counter, self.colored(BLUE, &name));
        }
    }


    /// Ask for several numbers (separated by whitespace). Exits with an error
    /// message on invalid input.
    pub(crate) fn select_dirs(&self, dirs: &[Directory]) -> Vec<String> {
        // All of them, so any can be selected
        self.list_dirs(dirs, dirs.len());

        self.prompt()
            .split_whitespace()
            .map(|num| {
                let n = self.parse_number(num, dirs.len());
                dirs[n - 1].name.clone()
            })
            .collect()
    }


    /// Parse a 1-based selection. Exits with an error message if it is not a
    /// number in `1..=max_num`.
    fn parse_number(&self, selected: &str, max_num: usize) -> usize {
        let number = match selected.parse::<usize>() {
            Ok(number) => number,
            Err(_) => fail(&format!("invalid selection '{}'", selected)),
        };
        if number > max_num || number < 1 {
            fail(&format!("invalid selection '{}' (1-{})", number, max_num));
        }
        number
    }


    /// Show the directories, paginated, and ask for one of them (Enter alone
    /// selects the first one, `e` shows the next page). Returns `None` if
    /// there are no directories.
    pub(crate) fn select_dir(&self, dirs: &[Directory]) -> Option<String> {
        if dirs.is_empty() {
            self.show_message("No matching directories");
            return None;
        }
        let page_size = self.config.max_results;
        let number_of_pages = dirs.len().div_ceil(page_size);
        let mut page = 0;

        loop {
            let start = page * page_size;
            let dirs_to_show = &dirs[start..];
            let hint = if number_of_pages > 1 { " (e: next page)" } else { "" };
            println!("[{}/{}]{}", page + 1, number_of_pages, hint);
            self.list_dirs(dirs_to_show, 0);

            let selected = self.prompt();
            if selected == "e" {
                page = (page + 1) % number_of_pages;
                continue;
            }
            let n = if selected.is_empty() {
                1
            } else {
                self.parse_number(&selected, dirs_to_show.len().min(page_size))
            };
            return Some(dirs[start + n - 1].name.clone());
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn help_colors_headers_and_terms_only() {
        assert_eq!(colored_help_line("Jumping:"), "\x1b[1;92mJumping:\x1b[0m");
        assert_eq!(
            colored_help_line("  -f SUBSTRING...   choose"),
            "  \x1b[1;96m-f\x1b[0m \x1b[36mSUBSTRING...\x1b[0m   choose",
        );
        for prose in ["  1. The visited directories", "     score first.", "theme = dark", "cz: jump"] {
            assert_eq!(colored_help_line(prose), prose);
        }
    }

    #[test]
    fn path_prefix_respects_component_boundaries() {
        assert_eq!(replace_path_prefix("/home/jo/x", "/home/jo", "~"), Some("~/x".to_string()));
        assert_eq!(replace_path_prefix("/home/jo", "/home/jo", "~"), Some("~".to_string()));
        assert_eq!(replace_path_prefix("/home/john/x", "/home/jo", "~"), None);
        assert_eq!(replace_path_prefix("/x", "", "~"), None);
    }
}
