//! The help text (also copied in the README; a test checks that they match).

pub(crate) const HELP: &str = "\
cz: jump to the directories you use, from anywhere.

Usage: z [OPTION] [DIRECTORY | SUBSTRING...]

Examples:
  z proj                  go to the best visited directory matching 'proj'
  z proj src              ... whose path contains both 'proj' and 'src'
  z ~/Downloads           go to a directory (and remember it)
  z                       choose among the most used directories
  z -                     go back to the previous directory
  z -p                    choose a project (git repository)
  z -u                    go up to the root of the current git repository
  z -a web                name the current directory: 'z web' goes there
  cp a.txt $(cz --path data)    use the best match in another command

How 'z SUBSTRING...' chooses:
  An alias (see -a) goes straight to its directory. Otherwise:
  1. The visited directories whose path contains all the substrings, best
     score (frequency and recency of the visits) first. Substrings without
     uppercase letters ignore case. With several matches, the 'substring'
     option decides (see Configuration). The current directory is only
     chosen if it is the only match.
  2. If none, the directories under ~ and up to 3 levels under the 'search'
     option (except hidden ones, node_modules, target, __pycache__, venv and
     the 'skip' option), closest to them first.
  3. If none, fuzzy matches in both: case and accents are ignored, and the
     letters of the last substring must appear in order in the directory
     name ('cntz' matches 'Contemporary-Z').
  The results of 2 and 3 are guesses, so they are always listed to choose.
  In the lists, type a number, Enter alone for the first one, or 'e' for the
  next page. Directories on network mounts (sshfs, NFS, SMB...) are left out
  unless -n is given.

Jumping:
  -                       go to the previous directory
  =                       go to the last visited directory
  -f SUBSTRING...         choose among all the matches
  -e SUBSTRING...         go to the match with the highest score
  -t SUBSTRING...         go to the match with the shortest path
  -b SUBSTRING...         go to the best match whose name contains them
  -u [SUBSTRING]          go up to the closest parent whose name contains
                            SUBSTRING or, without it, to the git root
  --                      treat what follows as directories or substrings,
                            even if it starts with '-'

Projects (git repositories):
  -p [SUBSTRING...]       choose among the projects of the visited
                            directories, the most used first
  -c SUBSTRING...         like 'z SUBSTRING...', inside the current project

Aliases:
  -a NAME [DIRECTORY]     name the current directory (or DIRECTORY), so that
                            'z NAME' goes there; a name moves if reused
  -a                      list the aliases
  -g [NAME]               go to the alias whose name matches NAME fuzzily
                            ('wb' matches 'web'), or choose among them
  --unalias NAME          remove an alias (the directory stays)

Database:
  -l [NUMBER]             list the best directories (max_results by default)
  -s                      show the directories with their scores and visits
  -r [SUBSTRING...]       choose directories to remove from the database
  --sync                  remove the directories that do not exist anymore
  --database-path         print the path of the database

Other:
  -n OPTION...            include the directories on network mounts; it goes
                            first, e.g. 'z -n -p' or 'z -n foo'
  --path SUBSTRING...     print the best match instead of going to it
  -y [SUBSTRING...]       copy the current directory (or the best match) to
                            the clipboard (with wl-copy, xclip or xsel)
  -h, --help              show this help
  -v, --version           show the version

Exit status: 0 if OK, 1 on errors (e.g. invalid selection), 2 on invalid
arguments.

Configuration ('option = value' lines in ~/.config/contemporary-z/cz.conf):
  theme           'dark' or 'bright'
  compact_paths   show /home/<user> as '~' and (/run)/media/<user> as '>'
  max_results     directories per page in the lists
  database_path   where the database is stored
  substring       where 'z SUBSTRING...' goes when there are several matches:
                    'score'     the highest score (the most used)
                    'shortest'  the shortest path
                    'basename'  the highest score whose name contains them
                    'none'      choose from a list
  max_age         limit of the sum of all the visits: when exceeded, they are
                    scaled down to 90% of it, and the directories that fall
                    below 1 visit are forgotten, except the ones with an
                    alias (higher keeps more history)
  search          other directories (separated by spaces) searched up to 3
                    levels deep, like ~ (e.g. '/mnt/data'; not inside ~)
  skip            directories (separated by spaces) not searched; relative
                    paths are relative to ~ (e.g. 'Downloads/old')
  ignore          directories (separated by spaces) never added to the
                    database, nor their subdirectories (e.g. '/tmp')

Default configuration:
--------------------------------------------------------------------------
# ~/.config/contemporary-z/cz.conf

theme = dark
max_results = 9
compact_paths = true
database_path = $HOME/.local/share/contemporary-z/directories.dir
substring = score
max_age = 10000
# search = /mnt/data
# skip = Downloads/old Music
# ignore = /tmp
--------------------------------------------------------------------------

Source code: <https://github.com/j-morano/contemporary-z>
";


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn readme_shows_the_same_help() {
        let readme = include_str!("../README.md");
        let start = readme.find("$ z --help\n").expect("help block in README") + "$ z --help\n".len();
        let end = start + readme[start..].find("```").unwrap();
        assert_eq!(readme[start..end].trim_end(), HELP.trim_end(), "update the README");
    }
}
