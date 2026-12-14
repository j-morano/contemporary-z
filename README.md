<p align="center">
  <img src="assets/contemporary-z_header_dark.png" alt="contemporary z"><br>
  A contemporary version of  <tt>z - jump around</tt>.
</p>

<p align="center">
  <a href="#key-features">Key Features</a> •
  <a href="#installation">Installation</a> •
  <a href="#how-to-use">How To Use</a>
</p>


https://user-images.githubusercontent.com/48717183/212571284-a4c27d27-203c-47a8-afd9-6856f1aaff96.mp4


## Key Features

**Contemporary-z** (`cz`) is a modern version of [z - jump around](https://github.com/rupa/z). It is implemented in Rust and utilizes temporary files for the inter-process communication with the shell.

For the time being, `cz` is available for [fish shell](https://github.com/fish-shell/fish-shell), [Bash](https://www.gnu.org/software/bash/) and [Zsh](https://www.zsh.org/). Furthermore, it should be relatively easy to adapt it to more shells; it is only necessary to translate into the language of the new shell the _z scripts_ (e.g. `z.sh`).

## Installation

### Availability

Linux-only.

- fish shell
- Bash
- Zsh

### Install/update using installation script (recommended)

To install `cz`, you can just run the installation script.

```shell
python -c "$(curl --proto '=https' --tlsv1.2 -sSf https://raw.githubusercontent.com/j-morano/contemporary-z/main/install)"
```


### Install manually using binary release

To install the program using the binary release, copy and paste the following commands in your terminal.

> [!NOTE]
> This is only for installing the first time, for updating, see [Update](#update).

> [!TIP]
> In the following snippets, you can replace `$HOME/.local/bin/` by any other dir in `$PATH`.


#### Fish

```shell
wget https://github.com/j-morano/contemporary-z/releases/latest/download/cz
chmod +x cz
mv cz $HOME/.local/bin/
wget https://raw.githubusercontent.com/j-morano/contemporary-z/main/z.fish
mkdir -p $HOME/.config/fish/functions
mv z.fish $HOME/.config/fish/functions
# Optional: tab completion
wget https://raw.githubusercontent.com/j-morano/contemporary-z/main/z-completions.fish
mkdir -p $HOME/.config/fish/completions
mv z-completions.fish $HOME/.config/fish/completions/z.fish
```

#### Bash/Zsh

```shell
wget https://github.com/j-morano/contemporary-z/releases/latest/download/cz
chmod +x cz
mv cz $HOME/.local/bin/
wget https://raw.githubusercontent.com/j-morano/contemporary-z/main/z.sh
cat z.sh >> $HOME/.bashrc  # or $HOME/.zshrc
```

#### Update

```shell
wget https://github.com/j-morano/contemporary-z/releases/latest/download/cz
chmod +x cz
mv cz $HOME/.local/bin/
```

Then update the shell function too, since it may have changed:

* Fish: download `z.fish` (and `z-completions.fish`) again and move them as above.
* Bash/Zsh: replace the `z` function in your `.bashrc`/`.zshrc` with the contents of [`z.sh`](https://raw.githubusercontent.com/j-morano/contemporary-z/main/z.sh).

### Install manually from source

To install `cz` from source, it is required to have installed [Cargo](https://doc.rust-lang.org/cargo/), the Rust _package manager_. You can install Rust, with `rustc` and `cargo`, following the instructions on [this](https://www.rust-lang.org/tools/install) page or from the official repositories of your distribution.

If this requirement is met, it is only necessary to clone the repository and run the specific installation script for the desired shell.


#### Clone the repository

```shell
git clone https://github.com/j-morano/contemporary-z.git
```

#### Install using Cargo

```shell
$HOME/.cargo/bin/cargo install --path .
```

> [!IMPORTANT]
> Ensure that `$HOME/.cargo/bin/` is in `$PATH` after the installation.

#### Add the function to the shell

> [!IMPORTANT]
> You must be inside the repository folder (`contemporary-z`) to run the commands as shown below.

##### Fish

Add the function to fish functions, and the tab completion to fish completions.

```shell
mkdir -p $HOME/.config/fish/functions $HOME/.config/fish/completions
cp z.fish $HOME/.config/fish/functions
cp z-completions.fish $HOME/.config/fish/completions/z.fish
```

##### Bash/Zsh

Add the code from `z.sh` to `.bashrc` (or `.zshrc`). For example:

```shell
cat z.sh >> $HOME/.bashrc
```

> [!NOTE]
> Since version 0.6.0, the shell function gives `cz` a private temporary file (`CZ_PATH_FILE`) to write the directory to `cd` to, instead of the shared `/tmp/cz_path`. If you installed the function before, update it with the current `z.fish` or `z.sh`. (Older functions still work through `$XDG_RUNTIME_DIR/cz_path` or `/tmp/cz_path_$USER`.)

## How to use

The default alias of Contemporary-z is `z`. However, if a different alias is preferred, it can be easily changed in the installation scripts. Hereafter, `cz` refers to the entire application, and `z` refers to the command.


### Usage

To see the usage of `cz`, you can just run it with the `--help` argument.

```
$ z --help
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
```
