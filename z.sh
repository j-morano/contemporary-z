z() {
    local zfile zout
    # cz writes the directory to cd to in a private temporary file
    zfile=$(mktemp) || return
    CZ_PATH_FILE="$zfile" cz "$@"
    zout=$(cat "$zfile")
    rm -f "$zfile"
    if [[ -n "$zout" ]]; then
        cd -- "$zout"
    fi
}

# Tab completion for z (bash only): the visited directories that match
if [ -n "$BASH_VERSION" ]; then
    _z_complete() {
        local IFS=$'\n'
        COMPREPLY=($(cz --complete "${COMP_WORDS[COMP_CWORD]}"))
    }
    complete -o filenames -F _z_complete z
fi
