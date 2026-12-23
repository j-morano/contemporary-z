//! Entry point: parse the arguments, load the configuration and the
//! database, run the command and save the database.

mod cli;
mod app;
mod config;
mod db;
mod search;
mod utils;
mod strings;
mod ui;


use utils::{colors_enabled, write_dir};

use std::env;
use std::process::exit;
use crate::cli::Command;
use crate::app::App;
use crate::config::Config;
use crate::db::Database;
use crate::strings::HELP;
use crate::ui::colored_help;



/// Report a wrong usage and exit (telling the shell not to cd).
fn usage_error(message: &str) -> ! {
    write_dir("".to_string());
    eprintln!("cz: {}\nTry 'cz --help' for more information.", message);
    exit(2);
}


fn main() {
    // Not env::args(): it panics on arguments that are not valid UTF-8
    let mut args = Vec::new();
    for arg in env::args_os().skip(1) {
        match arg.into_string() {
            Ok(arg) => args.push(arg),
            Err(_) => usage_error("arguments must be valid UTF-8"),
        }
    }
    // '-n' (before anything else) includes the directories on network mounts
    let with_network = args.first().is_some_and(|arg| arg == "-n");
    if with_network {
        args.remove(0);
    }
    let command = match cli::parse(&args) {
        Ok(command) => command,
        Err(message) => usage_error(&message),
    };

    // Tell the shell not to cd anywhere unless a command says otherwise
    write_dir("".to_string());

    // These do not need the database
    match command {
        Command::Help => {
            // Colors only for terminals, so the help can also be piped
            if colors_enabled() {
                println!("{}", colored_help(HELP));
            } else {
                println!("{}", HELP);
            }
            return;
        }
        Command::Version => {
            println!("cz {}", env!("CARGO_PKG_VERSION"));
            return;
        }
        _ => {}
    }

    let config = Config::load();
    let db = Database::load(&config.database_path);
    let app = &mut App::new(config, db, with_network);
    match command {
        Command::Help | Command::Version => unreachable!(),
        Command::DatabasePath => app.show_database_path(),
        Command::Previous => app.go_to_previous(),
        Command::Last => app.go_to_last(),
        Command::List(max_num) => app.list_existent(max_num),
        Command::Remove(patterns) => app.remove_dirs(&patterns),
        // Remove directories which do not exist
        Command::Sync => app.sync_dirs(),
        Command::Find(patterns) => app.list_matching_dirs(&patterns),
        Command::Up(pattern) => app.go_up(pattern.as_deref()),
        Command::Scores => app.show_scores(),
        Command::Projects(patterns) => app.go_to_project(&patterns),
        Command::InProject(patterns) => app.cd_in_project(&patterns),
        Command::PrintPath(patterns) => {
            // For other commands: the database does not change
            app.print_path(&patterns);
            return;
        }
        Command::Copy(patterns) => {
            // The database does not change
            app.copy_path(&patterns);
            return;
        }
        Command::Alias { name, dir } => app.add_alias(&name, dir.as_deref()),
        Command::Aliases => app.list_aliases(),
        Command::Unalias(name) => app.remove_alias(&name),
        Command::GoToAlias(name) => app.go_to_alias(name.as_deref()),
        Command::Cd { patterns, mode } => app.do_cd(&patterns, mode),
        // No arguments: list stored dirs to select one interactively
        Command::Select => app.interactive_cd(),
    }
    app.save();
}
