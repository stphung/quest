#!/bin/bash
# Formats the code after a coding agent edits a file. Works in any worktree.
# The agent sends the tool call as JSON on stdin. Claude Code names the file in
# "file_path". Codex sends a patch in "command", which can name several files,
# relative to "cwd".

INPUT=$(cat)

# Prints the string values of a JSON key
json_values() { grep -oE "\"$1\" *: *\"[^\"]*\"" <<<"$INPUT" | cut -d'"' -f4; }

CWD=$(json_values cwd | head -1)
CWD=${CWD:-$PWD}

FILES=$(json_values file_path | head -1)
if [ -z "$FILES" ]; then
    # Line breaks in the patch arrive as \n, so a path ends at the next backslash
    FILES=$(grep -oE '\*\*\* (Add File|Update File|Move to): [^\\"]+' <<<"$INPUT" | sed 's/^[^:]*: //')
fi

# The nearest Cargo.toml above each file, or above the working directory if no
# file was named. A file that isn't in a Rust project has none.
manifests() {
    local file dir
    while IFS= read -r file; do
        case $file in
            "") dir=$CWD ;;
            /*) dir=$(dirname "$file") ;;
            *) dir=$(dirname "$CWD/$file") ;;
        esac
        while [ "$dir" != "/" ] && [ "$dir" != "." ]; do
            if [ -f "$dir/Cargo.toml" ]; then
                echo "$dir/Cargo.toml"
                break
            fi
            dir=$(dirname "$dir")
        done
    done <<<"$FILES" | sort -u
}

manifests | while IFS= read -r manifest; do
    cargo fmt --manifest-path "$manifest" >/dev/null 2>&1
done
exit 0
