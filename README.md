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

**Contemporary-z** (`cz`) is a modern version of [z - jump around](https://github.com/rupa/z): it remembers the directories you visit and takes you back to them with a few letters.

* **Frecency**: `z proj` goes to the most frequently and recently used directory whose path contains `proj` (`z proj src` narrows it down). Lowercase substrings ignore case.
* **Finds directories you have never visited**: if nothing matches, it searches your home directory, and then fuzzily (`z cntz` finds `Contemporary-Z`, ignoring case and accents).
* **Projects**: `z -p` lists your git repositories, the most used first; `z -c foo` searches only inside the current one; `z -u` goes up to its root (and `z -u foo` to the closest parent whose name contains `foo`).
* **Handy shortcuts**: `z -` goes back, tab completion, and `cz --path foo` prints the best match for use in other commands.
* **Fast and simple**: a single static binary without dependencies, a plain-text database, and directories on network mounts left out (unless `-n`) so slow mounts never get in the way.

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
  cp a.txt $(cz --path data)    use the best match in another command

How 'z SUBSTRING...' chooses:
  1. The visited directories whose path contains all the substrings, best
     score (frequency and recency of the visits) first. Substrings without
     uppercase letters ignore case. With several matches, the 'substring'
     option decides (see Configuration). The current directory is only
     chosen if it is the only match.
  2. If none, the directories under ~ (except hidden ones, node_modules,
     target, __pycache__, venv and the 'skip' option), closest to ~ first.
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
  --complete [SUBSTRING...]
                          print the matches, one per line (tab completion)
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
                    below 1 visit are forgotten (higher keeps more history)
  skip            directories (separated by spaces) not searched under ~;
                    relative paths are relative to ~ (e.g. 'Downloads/old')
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
# skip = Downloads/old Music
# ignore = /tmp
--------------------------------------------------------------------------

Source code: <https://github.com/j-morano/contemporary-z>
```
