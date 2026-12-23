//! Command-line parsing, without dependencies.

use crate::config::Mode;


#[derive(Debug, PartialEq)]
pub(crate) enum Command {
    /// No arguments: choose among the stored dirs.
    Select,
    Version,
    Help,
    DatabasePath,
    Previous,
    Last,
    Sync,
    /// `-l [NUMBER]`
    List(Option<usize>),
    /// `-r [SUBSTRING]...`
    Remove(Vec<String>),
    /// `-f SUBSTRING...`
    Find(Vec<String>),
    /// `-u [SUBSTRING]`
    Up(Option<String>),
    /// `-s`
    Scores,
    /// `-p [SUBSTRING]...`
    Projects(Vec<String>),
    /// `-c SUBSTRING...`
    InProject(Vec<String>),
    /// `--path SUBSTRING...`
    PrintPath(Vec<String>),
    /// `-y [SUBSTRING]...`
    Copy(Vec<String>),
    /// `-a NAME [DIRECTORY]`
    Alias { name: String, dir: Option<String> },
    /// `-a`
    Aliases,
    /// `--unalias NAME`
    Unalias(String),
    /// `-g [NAME]`
    GoToAlias(Option<String>),
    /// A dir or substrings; `mode` overrides the configured one.
    Cd { patterns: Vec<String>, mode: Option<Mode> },
}


/// Parse the command-line arguments (without the program name). All the
/// validation happens here, so commands can rely on well-formed input.
pub(crate) fn parse(args: &[String]) -> Result<Command, String> {
    let (first, rest) = match args.split_first() {
        Some((first, rest)) => (first.as_str(), rest),
        None => return Ok(Command::Select),
    };

    // Shorthands for the two most common kinds of options
    let alone = |command| no_arguments(first, rest, command);
    let forced = |mode| Ok(Command::Cd { patterns: substrings(first, rest)?, mode: Some(mode) });

    match first {
        "-v" | "--version" => alone(Command::Version),
        "-h" | "--help" => alone(Command::Help),
        "--database-path" => alone(Command::DatabasePath),
        "-" => alone(Command::Previous),
        "=" => alone(Command::Last),
        "--sync" => alone(Command::Sync),
        "-l" => match rest {
            [] => Ok(Command::List(None)),
            [number] => number
                .parse()
                .map(|n| Command::List(Some(n)))
                .map_err(|_| format!("invalid number '{}'", number)),
            _ => Err("'-l' takes at most one number".to_string()),
        },
        "-r" => Ok(Command::Remove(rest.to_vec())),
        "-f" => Ok(Command::Find(substrings(first, rest)?)),
        "-s" => alone(Command::Scores),
        "-p" => Ok(Command::Projects(rest.to_vec())),
        "-c" => Ok(Command::InProject(substrings(first, rest)?)),
        "--path" => Ok(Command::PrintPath(substrings(first, rest)?)),
        "-y" => Ok(Command::Copy(rest.to_vec())),
        "-a" => match rest {
            [] => Ok(Command::Aliases),
            [name] => Ok(Command::Alias { name: alias(name)?, dir: None }),
            [name, dir] => Ok(Command::Alias { name: alias(name)?, dir: Some(dir.clone()) }),
            _ => Err("'-a' takes a name and at most one directory".to_string()),
        },
        "-g" => match rest {
            [] => Ok(Command::GoToAlias(None)),
            [name] => Ok(Command::GoToAlias(Some(name.clone()))),
            _ => Err("'-g' takes at most one name".to_string()),
        },
        "--unalias" => match rest {
            [name] => Ok(Command::Unalias(name.clone())),
            _ => Err("'--unalias' takes one name".to_string()),
        },
        "-u" => match rest {
            [] => Ok(Command::Up(None)),
            [pattern] => Ok(Command::Up(Some(pattern.clone()))),
            _ => Err("'-u' takes at most one substring".to_string()),
        },
        "-t" => forced(Mode::Shortest),
        "-e" => forced(Mode::Score),
        "-b" => forced(Mode::Basename),
        // Everything after '--' is a dir or substring, even if it looks like
        // an option
        "--" => match rest {
            [] => Err("expected a directory or substring after '--'".to_string()),
            _ => Ok(Command::Cd { patterns: rest.to_vec(), mode: None }),
        },
        option if option.starts_with('-') => Err(format!("unknown option '{}'", option)),
        _ => Ok(Command::Cd { patterns: args.to_vec(), mode: None }),
    }
}


/// For options that take no arguments.
fn no_arguments(option: &str, rest: &[String], command: Command) -> Result<Command, String> {
    match rest.first() {
        None => Ok(command),
        Some(extra) => Err(format!("unexpected argument '{}' after '{}'", extra, option)),
    }
}


/// A valid alias: something that 'z NAME' cannot take as a path or an option.
fn alias(name: &str) -> Result<String, String> {
    let valid = !name.is_empty()
        && !name.starts_with('-')
        && !name.contains('/')
        && !name.chars().any(char::is_whitespace)
        && !["=", ".", "..", "~"].contains(&name);
    if valid {
        Ok(name.to_string())
    } else {
        Err(format!("invalid alias '{}' (no '/', spaces or leading '-')", name))
    }
}


/// For options that take one or more substrings.
fn substrings(option: &str, rest: &[String]) -> Result<Vec<String>, String> {
    if rest.is_empty() {
        Err(format!("'{}' requires at least one substring", option))
    } else {
        Ok(rest.to_vec())
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    fn parse_str(args: &str) -> Result<Command, String> {
        let args: Vec<String> = args.split_whitespace().map(String::from).collect();
        parse(&args)
    }

    fn cd(patterns: &[&str], mode: Option<Mode>) -> Result<Command, String> {
        Ok(Command::Cd {
            patterns: patterns.iter().map(|p| p.to_string()).collect(),
            mode,
        })
    }

    #[test]
    fn no_arguments_selects() {
        assert_eq!(parse_str(""), Ok(Command::Select));
    }

    #[test]
    fn plain_arguments_are_dirs_or_substrings() {
        assert_eq!(parse_str("foo"), cd(&["foo"], None));
        assert_eq!(parse_str("foo bar"), cd(&["foo", "bar"], None));
        assert_eq!(parse_str("2024"), cd(&["2024"], None));
    }

    #[test]
    fn forced_modes_need_substrings() {
        assert_eq!(parse_str("-t foo"), cd(&["foo"], Some(Mode::Shortest)));
        assert_eq!(parse_str("-e foo bar"), cd(&["foo", "bar"], Some(Mode::Score)));
        assert_eq!(parse_str("-b foo"), cd(&["foo"], Some(Mode::Basename)));
        for option in ["-t", "-e", "-b", "-f", "-c", "--path"] {
            assert!(parse_str(option).is_err(), "{} without substring", option);
        }
    }

    #[test]
    fn projects_take_any_number_of_substrings() {
        assert_eq!(parse_str("-p"), Ok(Command::Projects(vec![])));
        assert_eq!(parse_str("-p foo"), Ok(Command::Projects(vec!["foo".to_string()])));
    }

    #[test]
    fn up_takes_at_most_one_substring() {
        assert_eq!(parse_str("-u"), Ok(Command::Up(None)));
        assert_eq!(parse_str("-u foo"), Ok(Command::Up(Some("foo".to_string()))));
        assert!(parse_str("-u foo bar").is_err());
    }

    #[test]
    fn simple_options_reject_extra_arguments() {
        assert_eq!(parse_str("-v"), Ok(Command::Version));
        assert_eq!(parse_str("--help"), Ok(Command::Help));
        assert_eq!(parse_str("-"), Ok(Command::Previous));
        assert_eq!(parse_str("="), Ok(Command::Last));
        assert!(parse_str("--sync now").is_err());
        assert!(parse_str("- foo").is_err());
    }

    #[test]
    fn list_takes_optional_number() {
        assert_eq!(parse_str("-l"), Ok(Command::List(None)));
        assert_eq!(parse_str("-l 5"), Ok(Command::List(Some(5))));
        assert!(parse_str("-l five").is_err());
        assert!(parse_str("-l 1 2").is_err());
    }

    #[test]
    fn remove_accepts_no_substrings() {
        assert_eq!(parse_str("-r"), Ok(Command::Remove(vec![])));
        assert_eq!(parse_str("-r foo"), Ok(Command::Remove(vec!["foo".into()])));
    }

    #[test]
    fn aliases_take_a_valid_name() {
        let alias = |name: &str, dir: Option<&str>| {
            Ok(Command::Alias { name: name.to_string(), dir: dir.map(String::from) })
        };
        assert_eq!(parse_str("-a"), Ok(Command::Aliases));
        assert_eq!(parse_str("-a web"), alias("web", None));
        assert_eq!(parse_str("-a web ~/site"), alias("web", Some("~/site")));
        assert!(parse_str("-a web a b").is_err());
        for name in ["-x", "a/b", ".", "..", "=", "~"] {
            assert!(parse(&["-a".to_string(), name.to_string()]).is_err(), "{}", name);
        }
        assert!(parse(&["-a".to_string(), "a b".to_string()]).is_err());
        assert_eq!(parse_str("--unalias web"), Ok(Command::Unalias("web".to_string())));
        assert_eq!(parse_str("-g"), Ok(Command::GoToAlias(None)));
        assert_eq!(parse_str("-g wb"), Ok(Command::GoToAlias(Some("wb".to_string()))));
        assert!(parse_str("-g a b").is_err());
        assert!(parse_str("--unalias").is_err());
        assert!(parse_str("--unalias a b").is_err());
    }

    #[test]
    fn unknown_options_are_errors_unless_after_double_dash() {
        assert!(parse_str("--sycn").is_err());
        assert!(parse_str("-x foo").is_err());
        assert_eq!(parse_str("-- -x"), cd(&["-x"], None));
        assert!(parse_str("--").is_err());
    }
}
