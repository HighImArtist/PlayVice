#!/usr/bin/env bash
# install.sh: PlayVice on this PC in one go (Linux). Run it from a terminal, or double-click it and pick "run in terminal".
#
#   launcher/install.sh [folder]        default folder: ~/Games/PlayVice
#   launcher/install.sh --all [folder]  also build larp v1.3.0 now (an hour or more) instead of on its first Play
#
# What it does:
#   1. checks the tools (git, curl, unzip, python3, clang, bubblewrap, Rust) and offers to install what is missing
#   2. builds PlayVice from launcher/ and puts it in the folder, with NVIDIA's DLSS files (downloaded from NVIDIA,
#      checked against sources.txt)
#   3. gets what a fork's build needs once (cargo-xwin and Microsoft's C runtime and Windows SDK, about 1 GB)
#   4. adds PlayVice to the application menu (and the desktop, when there is a Desktop folder)
# No fork is built here: press Play on one and PlayVice builds it from its source, once. Nothing of the game is in
# this repository: you point PlayVice at your own copy on its first start.
# Running it again updates PlayVice; data/ (saves, caches, settings, your own forks) is kept.
set -euo pipefail
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
ALL=0 OUT=
for a in "$@"; do
    case "$a" in
        --all) ALL=1 ;;
        -h | --help) sed -n '2,16p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'; exit 0 ;;
        -*) echo "install: unknown option $a" >&2; exit 2 ;;
        *) OUT=$a ;;
    esac
done
OUT=$(realpath -m "${OUT:-$HOME/Games/PlayVice}")
say() { printf '\n== %s\n' "$*"; }
die() { printf 'install: %s\n' "$*" >&2; exit 1; }
need() { command -v "$1" >/dev/null 2>&1; }
# ask QUESTION: yes on Enter; no when there is nobody to ask
ask() { local r; [ -t 0 ] || return 1; printf '%s [Y/n] ' "$1"; read -r r || return 1; case "$r" in '' | y | Y | yes | j | J | ja) return 0 ;; *) return 1 ;; esac; }

[ "$(uname -s)" = Linux ] || die "this is the Linux installer. On Windows: install.cmd"
[ "$(id -u)" != 0 ] || die "run it as yourself, not as root"

say "Tools"
PATH="${CARGO_HOME:-$HOME/.cargo}/bin:$PATH"
# clang and the linker where they are not system packages: PLAY_TOOL_PATH, folders separated by colons (the default is
# this project's own PC; a folder is used only when it is there)
IFS=: read -r -a tool_path <<<"${PLAY_TOOL_PATH:-$HOME/.playvice-tools/toolchain/root/usr/lib/llvm-21/bin:$HOME/.playvice-tools/linker-shim}"
for d in "${tool_path[@]}"; do if [ -d "$d" ]; then PATH="$d:$PATH"; fi; done
need clang || for d in /usr/lib/llvm-*/bin /usr/lib64/llvm*/bin /opt/llvm*/bin; do
    if [ -x "$d/clang" ]; then PATH="$PATH:$d"; break; fi
done
missing=()
for t in git curl unzip python3 clang bwrap cc; do need "$t" || missing+=("$t"); done
if ((${#missing[@]})); then
    cmd=
    if need apt-get; then cmd="sudo apt-get install -y git curl unzip python3 clang bubblewrap build-essential"
    elif need dnf; then cmd="sudo dnf install -y git curl unzip python3 clang bubblewrap gcc"
    elif need pacman; then cmd="sudo pacman -S --needed git curl unzip python clang bubblewrap base-devel"
    elif need zypper; then cmd="sudo zypper install -y git curl unzip python3 clang bubblewrap gcc"
    fi
    echo "Missing: ${missing[*]}"
    [ -n "$cmd" ] || die "install them with your system's package manager (bwrap is the package bubblewrap), then run this again"
    echo "They come from your system's packages: $cmd"
    ask "Run that now (it asks for your password)?" || die "run it yourself, then run this again"
    $cmd
fi
if ! need rustup; then
    echo "Rust is missing. Its own installer (https://rustup.rs) puts it in your home folder, without a password."
    ask "Install Rust now?" || die "install it from https://rustup.rs, then run this again"
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain none
    PATH="$HOME/.cargo/bin:$PATH"
    need rustup || die "Rust was installed but is not found: open a new terminal and run this again"
fi
export PATH
for t in gamescope; do need "$t" || echo "Note: $t is not installed. PlayVice works without it (the box \"gamescope window\" stays off)."; done

parts=(--only launcher --only nvidia)
[ "$ALL" = 1 ] && parts+=(--only cnf-130)
"$HERE/build-all.sh" "${parts[@]}" "$OUT"

say "What a fork's build needs (once)"
need cargo-xwin || cargo install --locked cargo-xwin
"$HERE/build-fork.sh" tools

say "Menu entry"
apps="${XDG_DATA_HOME:-$HOME/.local/share}/applications"
mkdir -p "$apps"
entry="$apps/playvice.desktop"
cat > "$entry" <<DESK
[Desktop Entry]
Type=Application
Name=PlayVice
Comment=One launcher for every fork: pick one, press Play
Exec="$OUT/PlayVice"
Path=$OUT
Icon=$OUT/icon.png
Terminal=false
Categories=Game;
StartupWMClass=playvice
DESK
chmod +x "$entry"
desk=$(xdg-user-dir DESKTOP 2>/dev/null || echo "$HOME/Desktop")
if [ -d "$desk" ] && [ "$desk" != "$HOME" ]; then cp "$entry" "$desk/PlayVice.desktop"; chmod +x "$desk/PlayVice.desktop"; fi
need update-desktop-database && update-desktop-database "$apps" >/dev/null 2>&1 || true

say "PlayVice is installed"
echo "Start it from the application menu, or: $OUT/PlayVice"
echo "First start: pick the folder of your own copy of the game. Then pick a fork and press Play; a fork that is not"
echo "built yet is built from its source first (a few minutes, once)."
