# Tab completion for z: the visited directories that match, best first
complete -c z -f -k -a '(cz --complete (commandline -ct))'
