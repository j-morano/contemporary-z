<p align="center">
  <img src="assets/contemporary-z_header_dark.png" alt="contemporary z"><br>
  A contemporary version of  <tt>z - jump around</tt>.
</p>

<p align="center">
  <a href="#key-features">Key Features</a> •
  <a href="#installation">Installation</a> •
  <a href="#how-to-use">How To Use</a>
</p>


## Key Features

**Contemporary-z** (`cz`) is a modern version of [z - jump around](https://github.com/rupa/z): it remembers the directories you visit and takes you back to them with a few letters.

* **Frecency**: `z proj` goes to the most frequently and recently used directory whose path contains `proj` (`z proj src` narrows it down). Lowercase substrings ignore case.
* **Finds directories you have never visited**: if nothing matches, it searches your home directory (and others you choose), and then fuzzily (`z cntz` finds `Contemporary-Z`, ignoring case and accents).
* **Projects**: `z -p` lists your git repositories, the most used first; `z -c foo` searches only inside the current one; `z -u` goes up to its root (and `z -u foo` to the closest parent whose name contains `foo`).
* **Aliases**: `z -a web` names the current directory, and then `z web` always goes there (`z -g wb` matches only alias names, fuzzily).
* **Handy shortcuts**: `z -` goes back, `z -y` copies the current directory to the clipboard, and `cz --path foo` prints the best match for use in other commands.
* **Fast and simple**: a single static binary without dependencies, a plain-text database, and directories on network mounts left out (unless `-n`) so slow mounts never get in the way.

## Installation

### Availability

Linux, with [fish](https://github.com/fish-shell/fish-shell) or [Bash](https://www.gnu.org/software/bash/). Other shells only need a translation of the small `z` function (see `z.sh` and `z.fish`).

### Install/update using installation script (recommended)

The installation script downloads the latest `cz` to `~/.local/bin` and sets up the `z` function for your shell (fish or bash, from `$SHELL`). Run it again to update.

```shell
python3 -c "$(curl --proto '=https' --tlsv1.2 -sSf https://raw.githubusercontent.com/j-morano/contemporary-z/main/install)"
```

To choose the shell, add `fish` or `bash` at the end of the command. In bash, the `z` code goes in `.bashrc` between `# >>> cz >>>` and `# <<< cz <<<`, so that updates can replace it.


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
```

#### Bash

```shell
wget https://github.com/j-morano/contemporary-z/releases/latest/download/cz
chmod +x cz
mv cz $HOME/.local/bin/
wget https://raw.githubusercontent.com/j-morano/contemporary-z/main/z.sh
cat z.sh >> $HOME/.bashrc
```

#### Update

```shell
wget https://github.com/j-morano/contemporary-z/releases/latest/download/cz
chmod +x cz
mv cz $HOME/.local/bin/
```

Then update the shell function too, since it may have changed:

* Fish: download `z.fish` again and move it as above. If you installed version 0.11.x, also remove `$HOME/.config/fish/completions/z.fish`.
* Bash: replace the `z` function in your `.bashrc` with the contents of [`z.sh`](https://raw.githubusercontent.com/j-morano/contemporary-z/main/z.sh).

### Install manually from source

To install `cz` from source, it is required to have installed [Cargo](https://doc.rust-lang.org/cargo/), the Rust _package manager_. You can install Rust, with `rustc` and `cargo`, following the instructions on [this](https://www.rust-lang.org/tools/install) page or from the official repositories of your distribution.

Then, clone the repository, install `cz` with Cargo, and add the `z` function to your shell.


#### Clone the repository

```shell
git clone https://github.com/j-morano/contemporary-z.git
cd contemporary-z
```

#### Install using Cargo

```shell
$HOME/.cargo/bin/cargo install --path .
```

> [!IMPORTANT]
> Ensure that `$HOME/.cargo/bin/` is in `$PATH` after the installation.

#### Add the function to the shell

From the repository folder (`contemporary-z`):

##### Fish

Add the function to fish functions.

```shell
mkdir -p $HOME/.config/fish/functions
cp z.fish $HOME/.config/fish/functions
```

##### Bash

Add the function in `z.sh` to `.bashrc`:

```shell
cat z.sh >> $HOME/.bashrc
```

## How to use

`cz` is the program, and `z` is the shell function that runs it and changes to the directory that it chooses (a program cannot change the directory of your shell by itself). To use another name than `z`, rename the function in `z.sh` or `z.fish`.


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
```
