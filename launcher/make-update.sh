#!/bin/sh
# make-update.sh FOLDER [LINUX-PROGRAM] [WINDOWS-PROGRAM]: fills FOLDER with what a PlayVice looks for at its update
# address (src/update.rs): the programs given and latest.txt, which names this source's version and each program's
# SHA-256. FOLDER is then an update address by itself (update=FOLDER in data/play.cfg), or its files are put where
# an https address serves them (a PlayVice built with PLAY_UPDATE_URL=https://... looks there).
set -eu
here=$(cd "$(dirname "$0")" && pwd)
out=${1:?make-update.sh FOLDER [LINUX-PROGRAM] [WINDOWS-PROGRAM]}
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' "$here/Cargo.toml" | head -n 1)
[ -n "$version" ] || { echo "make-update: no version in Cargo.toml" >&2; exit 1; }
mkdir -p "$out"
{
    printf 'version=%s\n' "$version"
    for pair in "linux:PlayVice:${2:-}" "windows:PlayVice.exe:${3:-}"; do
        system=${pair%%:*}; rest=${pair#*:}; name=${rest%%:*}; file=${rest#*:}
        [ -n "$file" ] || continue
        [ -f "$file" ] || { echo "make-update: $file is not a file" >&2; exit 1; }
        cp "$file" "$out/$name.part" && mv "$out/$name.part" "$out/$name"
        printf '%s=%s %s\n' "$system" "$name" "$(sha256sum "$out/$name" | cut -d' ' -f1)"
    done
} > "$out/latest.txt.part"
mv "$out/latest.txt.part" "$out/latest.txt"
cat "$out/latest.txt"
