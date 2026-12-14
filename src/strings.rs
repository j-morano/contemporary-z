pub(crate) const HELP: &str = "\
Usage: z [OPTION]... [DIRECTORY|SUBSTRING]...

FUNCTIONALITY:
  * If no option nor directory or substrings are specified, 'cz' prints a
    numbered list of the most 'frecent' directories to select one of them by
    introducing its number.
  * If a directory name is introduced, 'cz' jumps to the directory (if
    available) and adds it to the directories database (if it is not already
    added).
  * If a substring or substrings are introduced, 'cz' searches in the database
    for coincidences. Case is ignored for substrings without uppercase
    letters. The selected directory will depend on the 'substring'
    configuration option (see Configuration section below). If there is only
    one result, it always 'cd's to it, regardless of the option. The current
    directory is only chosen if it is the only result. If there are no
    results, 'cz' searches the directories under the home directory
    (except hidden ones, node_modules, target, __pycache__, venv and the ones
    in the 'skip' option), and the closest matches to the home directory are
    listed to select one of them. If there are still no results, the search
    is fuzzy, both in the database and in the home directory: case and
    accents are ignored, and the letters of the last substring must appear in
    order in the directory name (e.g. 'cntz' matches 'Contemporary-Z').
  * In the selection lists, Enter alone selects the first directory, and 'e'
    shows the next page.

OPTIONS:
Mandatory arguments to long options are mandatory for short options too.
  -                          go to the previous directory.
  =                          go to the last visited directory.
  -b SUBSTRING               force substring matching by basename.
  -c SUBSTRING               like SUBSTRING, but only inside the current git
                               repository.
      --complete [SUBSTRING] print the matching directories, one per line
                               (used by the tab completion of the shell).
  --database-path            show the path of the directories database.
  -e SUBSTRING               force substring matching by score.
  -f SUBSTRING               force substring match list for SUBSTRING
  -l [NUMBER]                list a certain NUMBER of directories by 'frecency';
                               if no NUMBER is provided, the max_results number
                               from configuration is used.
  -n OPTION...               include the directories on network mounts (e.g.
                               sshfs, NFS, SMB), which are left out otherwise.
                               It goes before anything else, e.g. 'z -n -p' or
                               'z -n foo'.
  -p [SUBSTRING]             choose among the git repositories of the visited
                               directories (that contain SUBSTRING), the ones
                               used the most first.
      --path SUBSTRING       print the best match instead of going to it (e.g.
                               'cp file (cz --path data)').
  -r                         remove a directory from the database, interactively.
  -s                         show the directories with their scores and visits.
  -t SUBSTRING               force substring matching by shortest path.
  -u [SUBSTRING]             go up to the closest parent directory whose name
                               contains SUBSTRING or, without SUBSTRING, to the
                               root of the current git repository.
      --                     treat all the following arguments as directory or
                               substrings, even if they start with '-'.
      --sync                 sync directories (remove all non-existent
                                directories).
  -h, --help                 display this help and exit.
  -v, --version              display version information and exit.

Exit status:
 0  if OK,
 1  if there is an error (e.g., invalid selection),
 2  if the arguments are invalid.


CONFIGURATION:
'cz' supports some configuration options. These options must be set in a file
with the following path: '~/.config/contemporary-z/cz.conf' using the format
'option = value'.

Configuration options:
  theme: string. Color theme.
      * Allowed values: 'dark', 'bright'
  compact_paths: bool. Replace '/home/<username>' by '~' and
      '/run/media/<username>' by '>'.
  max_results: int. Maximum results to show in the directory list.
  database_path: string. Directory where the directories database is/will
      be located.
  substring: string. Which dir to select when substring(s) are introduced.
      * Allowed values:
          - 'shortest': go to the directory with the shortest path name.
          - 'score': go to the directory with the highest score (most 'frecent'
              dir).
          - 'none': show selection list.
          - 'basename': go to the directory with the highest score (most 'frecent'
              dir) whose _basename_ matches the substring(s).
  max_age: int. Maximum sum of the visit counters of all the directories. When
      it is exceeded, all the counters are scaled down (to 90% of max_age) and
      the directories that fall below 1 visit are forgotten. Higher values keep
      more history.
  skip: paths separated by spaces. Directories that are not searched when the
      database has no results. Relative paths (e.g. 'Downloads/old') are
      relative to the home directory.
  ignore: paths separated by spaces. Directories that are never added to the
      database, nor their subdirectories (e.g. '/tmp').


Default config:
-------------------------------------------------------------------
# ~/.config/contemporary-z/cz.conf

theme = dark
max_results = 9
compact_paths = true
database_path = $HOME/.local/share/contemporary-z/directories.dir
substring = score
max_age = 10000
skip =
ignore =
-------------------------------------------------------------------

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
