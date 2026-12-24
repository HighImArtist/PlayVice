#!/usr/bin/env bash
# build-fork.sh: gets a fork's source and builds its Windows program on this PC, by itself. PlayVice runs it the first
# time you press Play on a fork that is not built yet; it also works by hand.
#
#   build-fork.sh                       shows the forks it knows and asks which one (or the address of your own)
#   build-fork.sh longroad              builds that fork
#   build-fork.sh https://github.com/someone/their-fork      your own fork: remembered, then built
#   build-fork.sh /path/to/a/git/folder                      a fork on this PC (what is committed; the folder is only read)
#   build-fork.sh list                  the forks and which of them are built
#   build-fork.sh tools                 only checks the tools and gets Microsoft's files for the build (install.sh does this)
#
#   --install FOLDER    also put the program into that PlayVice folder (FOLDER/layers/<fork>/), ready to start
#   --newest            the fork's newest source instead of the version forks.txt names (own forks: always the newest)
#   --at COMMIT|TAG     that version
#   --fetch             only download (the source and its Rust packages); nothing is compiled
#   --rebuild           compile again even when that version is built already
#   --package NAME      the program to build, when the fork has several
#   --features LIST     Cargo features for it
#   JOBS=6              parallel compile jobs (default 6; the build runs at the lowest priority, nice 19)
#
# Where things go (FORKS_DIR, default ~/Games/forks):
#   <fork>/src          the source as downloaded: never changed
#   <fork>/bin          the built program, Microsoft's d3dcompiler_47.dll beside it, and BUILD.txt (what it was built
#                       from and how PlayVice starts it)
#   <fork>/build.log    the last build's output
#   own-forks.txt      the forks you added yourself (OWN_LIST names another file; PlayVice uses data/own-forks.txt)
# The forks it knows are in forks.txt beside this script, one line per fork.
#
# A build runs code the fork's author wrote (build scripts). So downloading the packages and compiling both run in a
# closed box (bubblewrap): the fork sees its own folder and the compilers, not the home folder, and the compile step
# has no network. Git never sends a login to a fork's address.
#
# Needs: git, bubblewrap, python3, curl, unzip, clang, and Rust through rustup with cargo-xwin (install.sh checks them).

set -euo pipefail
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
ROOT=${FORKS_DIR:-$HOME/Games/forks}
LIST=$HERE/forks.txt
OWN=${OWN_LIST:-$ROOT/own-forks.txt}
JOBS=${JOBS:-6}
TARGET=x86_64-pc-windows-msvc
RUSTUP_DIR=${RUSTUP_HOME:-$HOME/.rustup}
CARGO_BIN=${CARGO_HOME:-$HOME/.cargo}/bin
XWIN=${XWIN_CACHE_DIR:-${XDG_CACHE_HOME:-$HOME/.cache}/cargo-xwin}
WORK=${PLAY_WORK:-${XDG_CACHE_HOME:-$HOME/.cache}/play-build}
# Copies of clang and the linker that are not system packages (colon-separated folders: PLAY_TOOL_DIRS to show the
# build, PLAY_TOOL_PATH to put on its PATH). The defaults are this project's own PC; each is used only when it is there.
IFS=: read -r -a TOOL_DIRS <<<"${PLAY_TOOL_DIRS:-$HOME/.playvice-tools/toolchain:$HOME/.playvice-tools/linker-shim}"
IFS=: read -r -a TOOL_PATH <<<"${PLAY_TOOL_PATH:-$HOME/.playvice-tools/toolchain/root/usr/lib/llvm-21/bin:$HOME/.playvice-tools/linker-shim}"

say() { printf '\n== %s\n' "$*"; }
die() { printf 'build-fork: %s\n' "$*" >&2; exit 1; }
trim() { local s=$1; s=${s#"${s%%[![:space:]]*}"}; s=${s%"${s##*[![:space:]]}"}; printf '%s' "$s"; }
slug() { printf '%s' "$1" | tr '[:upper:]' '[:lower:]' | tr -c 'a-z0-9' '-' | sed 's/^-*//; s/-*$//'; }
src_txt() { sed -n "s/^$1=//p" "$HERE/sources.txt" 2>/dev/null | head -n 1; }

# ---------------------------------------------------------------- the list
entries() {   # every fork as id|name|card|address|commit|program|note
    local f line id name card addr commit prog note
    for f in "$LIST" "$OWN"; do
        [ -f "$f" ] || continue
        while IFS= read -r line || [ -n "$line" ]; do
            case "$line" in '#'*) continue ;; esac
            IFS='|' read -r id name card addr commit prog note <<<"$line"
            id=$(trim "$id"); addr=$(trim "${addr:-}")
            if [ -n "$id" ] && [ -n "$addr" ]; then
                printf '%s|%s|%s|%s|%s|%s|%s\n' "$id" "$(trim "${name:-}")" "$(trim "${card:-}")" "$addr" "$(trim "${commit:-}")" "$(trim "${prog:-}")" "$(trim "${note:-}")"
            fi
        done <"$f"
    done
}
lookup() { entries | awk -F'|' -v id="$1" '$1 == id { print; exit }'; }
state() {
    local b=$ROOT/$1/bin/BUILD.txt
    if [ -f "$b" ]; then printf 'built %s from %s' "$(sed -n 's/^built: *//p' "$b")" "$(sed -n 's/^commit: *//p' "$b" | cut -c1-10)"
    elif [ -d "$ROOT/$1/src/.git" ]; then printf 'downloaded, not built'
    else printf 'not built'; fi
}
show() {
    local n=0 id name card addr commit prog note
    while IFS='|' read -r id name card addr commit prog note; do
        n=$((n + 1))
        printf '  %2d  %-16s %-22s %-7s %s\n' "$n" "$id" "$name" "${card:-any}" "$(state "$id")"
        if [ -n "$note" ]; then printf '      %s\n' "$note"; fi
    done < <(entries)
}

# git for a fork's address: https only (or a folder on this PC), no login sent, no hooks, none of this PC's git settings
fork_git() {
    local how=https; if [ -d "$ADDR" ]; then how=file; fi
    GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null GIT_TERMINAL_PROMPT=0 \
        git -c core.hooksPath=/dev/null -c advice.detachedHead=false -c protocol.allow=never -c "protocol.$how.allow=always" "$@"
}
is_address() {
    [[ $1 =~ ^https://[A-Za-z0-9._~/:@%+-]+$ ]] || { [ -d "$1" ] && git -C "$1" rev-parse --git-dir >/dev/null 2>&1; }
}
taken() { [ -z "$1" ] || [ "$1" = list ] || [ -n "$(lookup "$1")" ] || { [ -e "$ROOT/$1" ] && [ ! -f "$ROOT/$1/.build-fork" ]; }; }
add_own() {   # an address -> its id, remembered in the own-forks list
    local given=$1 addr id owner known
    if [ -d "$given" ]; then given=$(cd "$given" && pwd); fi
    addr=${given%/}; addr=${addr%.git}
    known=$(entries | awk -F'|' -v a="$addr" '{ b = $4; sub(/\/$/, "", b); sub(/\.git$/, "", b) } b == a { print $1; exit }')
    if [ -n "$known" ]; then printf '%s' "$known"; return; fi
    ADDR=$given
    fork_git ls-remote --exit-code "$given" HEAD >/dev/null 2>&1 || die "cannot read $given (is the address right, and is it public?)"
    id=$(slug "$(basename "$addr")"); owner=$(slug "$(basename "$(dirname "$addr")")")
    # a name already in use (the list, a command, a folder this script did not make) gets the owner in front
    if taken "$id"; then id=$owner-$id; fi
    if taken "$id"; then die "the name $id is taken: add the fork by hand to $OWN (id | name | card | address | commit | program | note)"; fi
    mkdir -p "$(dirname "$OWN")"
    [ -f "$OWN" ] || printf '# Forks added by hand, as   id | name | card | address | commit | program | note   (see forks.txt)\n' >"$OWN"
    printf '%s | %s | any | %s | | | own fork, added %s\n' "$id" "$(basename "$addr")" "$given" "$(date +%Y-%m-%d)" >>"$OWN"
    printf '%s' "$id"
}

# ---------------------------------------------------------------- tools and the closed box
tools() {
    local t p missing=()
    for p in "${TOOL_PATH[@]}"; do if [ -d "$p" ]; then PATH=$p:$PATH; fi; done
    # clang can live only in LLVM's own folder
    command -v clang >/dev/null || for p in /usr/lib/llvm-*/bin /usr/lib64/llvm*/bin /opt/llvm*/bin; do
        if [ -x "$p/clang" ]; then PATH=$PATH:$p; TOOL_PATH+=("$p"); break; fi
    done
    PATH=$CARGO_BIN:$PATH
    for t in git bwrap rustup cargo cargo-xwin clang python3 sha256sum curl unzip; do command -v "$t" >/dev/null || missing+=("$t"); done
    if ((${#missing[@]})); then
        die "missing: ${missing[*]}. Run install.sh beside this script: it says how to get each (Rust: https://rustup.rs; cargo-xwin: cargo install --locked cargo-xwin; bwrap is the package bubblewrap)"
    fi
    if [ ! -f "$XWIN/xwin/DONE" ]; then
        say "Microsoft's C runtime and Windows SDK for the build (once, about 1 GB)"
        mkdir -p "$ROOT"; (cd "$ROOT" && cargo xwin cache xwin)
    fi
}
box() {   # box net|offline DIR CMD...: CMD started in DIR/src, with DIR (the fork's own folder) as the only writable place
    local net=$1 dir=$2 p path=$CARGO_BIN:/usr/bin:/bin a; shift 2
    a=(bwrap --die-with-parent --new-session --unshare-pid --unshare-ipc --unshare-uts --unshare-cgroup-try --clearenv
        --ro-bind /usr /usr --symlink usr/bin /bin --symlink usr/sbin /sbin --symlink usr/lib /lib --symlink usr/lib64 /lib64
        --ro-bind /etc /etc --proc /proc --dev /dev --tmpfs /tmp --tmpfs /run --tmpfs "$HOME"
        --ro-bind "$RUSTUP_DIR" "$RUSTUP_DIR" --ro-bind "$CARGO_BIN" "$CARGO_BIN")
    for p in "${TOOL_DIRS[@]}"; do if [ -d "$p" ]; then a+=(--ro-bind "$p" "$p"); fi; done
    for ((p = ${#TOOL_PATH[@]} - 1; p >= 0; p--)); do if [ -d "${TOOL_PATH[p]}" ]; then path=${TOOL_PATH[p]}:$path; fi; done
    # Microsoft's files as cargo-xwin keeps them: seen by the build, and whatever the build writes there is thrown away
    a+=(--overlay-src "$XWIN" --tmp-overlay "$XWIN")
    if [ "$net" = net ]; then a+=(--ro-bind-try /run/systemd/resolve /run/systemd/resolve); else a+=(--unshare-net); fi
    a+=(--bind "$dir" "$dir" --chdir "$dir/src"
        --setenv HOME "$HOME" --setenv USER "$(id -un)" --setenv LOGNAME "$(id -un)" --setenv LANG C.UTF-8 --setenv PATH "$path"
        --setenv RUSTUP_HOME "$RUSTUP_DIR" --setenv CARGO_HOME "$dir/cargo-home" --setenv CARGO_TARGET_DIR "$dir/src/target"
        --setenv XWIN_CACHE_DIR "$XWIN" --setenv RUSTUP_AUTO_INSTALL 0
        --setenv TMPDIR "$dir/tmp" --setenv CARGO_FEATURE_PURE 1)   # blake3 in Rust instead of assembly that needs Microsoft's assembler
    "${a[@]}" -- "$@"
}
# which program the workspace builds: "package program folder", or "? the,programs,there,are"
PICK='
import json, os, sys
want = sys.argv[1]
meta = json.load(sys.stdin)
root = meta["workspace_root"].rstrip("/") + "/apps/"
bins = [(p["name"], t["name"], p["manifest_path"]) for p in meta["packages"] for t in p["targets"] if "bin" in t["kind"]]
def pick():
    if want:
        return [b for b in bins if want in b[:2]][:1]
    for group in ([b for b in bins if b[2].startswith(root)], bins):
        if len(group) == 1:
            return group
        for known in ("victory", "darner", "larp", "xcl"):
            hit = [b for b in group if b[1] == known]
            if hit:
                return hit[:1]
    return []
got = pick()
print(got[0][0], got[0][1], os.path.dirname(got[0][2])) if got else print("?", ",".join(sorted({b[1] for b in bins})) or "none")
'
# Microsoft's d3dcompiler_47.dll (Windows has it; under Proton it goes beside each program, Wine's own cannot compile
# these forks' helper shaders): a copy already on this PC when it is the right file, else from Microsoft's SDK package
d3dcompiler() {
    local want f url pkg entry
    want=$(src_txt d3dcompiler.dll.sha256); want=${want:-d28d341306db9067c779d2cfe5865c3840e3a863efa47a2e0b0d4a1b906f6158}
    for f in "${D3DCOMPILER_47:-}" "$WORK/dl/d3dcompiler_47.dll" "${INSTALL:+$INSTALL/layers}"/*/d3dcompiler_47.dll "$ROOT"/*/bin/d3dcompiler_47.dll; do
        if [ -f "$f" ] && echo "$want  $f" | sha256sum -c --status 2>/dev/null; then printf '%s\n' "$f"; return; fi
    done
    url=$(src_txt d3dcompiler.url)
    url=${url:-https://api.nuget.org/v3-flatcontainer/microsoft.windows.sdk.cpp/10.0.28000.2957/microsoft.windows.sdk.cpp.10.0.28000.2957.nupkg}
    mkdir -p "$WORK/dl"; pkg=$WORK/dl/$(basename "$url")
    [ -f "$pkg" ] || { echo "downloading Microsoft's d3dcompiler_47.dll (in the Windows SDK package)" >&2; curl -fL --retry 3 -sS -o "$pkg.part" "$url" && mv "$pkg.part" "$pkg"; } || return 1
    entry=$(unzip -Z1 "$pkg" | grep -i 'Redist/D3D/x64/d3dcompiler_47.dll$' | head -n 1)
    [ -n "$entry" ] && unzip -p "$pkg" "$entry" >"$WORK/dl/d3dcompiler_47.dll" || return 1
    echo "$want  $WORK/dl/d3dcompiler_47.dll" | sha256sum -c --status || return 1
    printf '%s\n' "$WORK/dl/d3dcompiler_47.dll"
}

# ---------------------------------------------------------------- one fork
install_into() {   # the fork's bin folder into the PlayVice folder
    local id=$1 dir=$2 out=$INSTALL/layers/$1
    [ -d "$INSTALL" ] || die "--install $INSTALL: no such folder"
    mkdir -p "$out"
    cp -p "$dir/bin/"*.exe "$dir/bin/SHA256SUMS" "$out/"
    if [ -f "$dir/bin/d3dcompiler_47.dll" ]; then cp -p "$dir/bin/d3dcompiler_47.dll" "$out/"; fi
    cp -p "$dir/bin/BUILD.txt" "$out/BUILD.txt"   # last: PlayVice takes the fork as installed when this file is there
    echo "installed: $out"
}
build() {
    local id name card pin prog note line dir src want
    line=$(lookup "$1"); [ -n "$line" ] || die "no fork named $1 (build-fork.sh list shows them)"
    IFS='|' read -r id name card ADDR pin prog note <<<"$line"
    dir=$ROOT/$id; src=$dir/src
    if [ -e "$dir" ] && [ ! -f "$dir/.build-fork" ]; then die "$dir was not made by build-fork.sh (a stock fork of the launcher?): not touched"; fi
    if [ -n "$AT" ]; then want=$AT; elif [ "$NEWEST" = 1 ] || [ -z "$pin" ]; then want=origin/HEAD; else want=$pin; fi
    # built before at this very version: nothing to compile
    if [ "$REBUILD" = 0 ] && [ "$FETCH_ONLY" = 0 ] && [ "$want" != origin/HEAD ] && [ -f "$dir/bin/BUILD.txt" ] &&
        [[ "$(sed -n 's/^commit: *//p' "$dir/bin/BUILD.txt")" == "$want"* ]] && ls "$dir/bin/"*.exe >/dev/null 2>&1; then
        echo "$name: version ${want:0:10} is built already ($dir/bin)"
        if [ -n "$INSTALL" ]; then install_into "$id" "$dir"; fi
        return
    fi
    tools
    if systemctl --user list-units 'play-*.scope' 'victory-game-*.scope' 'stock-*.scope' --state=active --no-legend --plain 2>/dev/null | grep -q .; then
        echo "note: a game is running. The build runs at the lowest priority, but it still takes $JOBS threads."
    fi

    say "$name: source ($ADDR)"
    mkdir -p "$dir/cargo-home" "$dir/tmp"; printf '%s\n' "$ADDR" >"$dir/.build-fork"
    if [ ! -d "$src/.git" ]; then
        fork_git clone --quiet --no-hardlinks "$ADDR" "$src" || die "could not download $ADDR"
    else
        [ -z "$(git -C "$src" status --porcelain --untracked-files=no)" ] || die "$src has changes; it is meant to stay as downloaded"
        fork_git -C "$src" remote set-url origin "$ADDR"
        fork_git -C "$src" fetch --quiet --tags --prune origin || die "could not reach $ADDR"
        fork_git -C "$src" remote set-head origin --auto >/dev/null
    fi
    fork_git -C "$src" checkout --quiet --detach "$want" 2>/dev/null || die "no version '$want' in $ADDR"
    if [ -f "$src/.gitmodules" ]; then fork_git -C "$src" submodule update --quiet --init --recursive; fi
    git -C "$src" log -1 --format='%h  %cs  %s' | cut -c1-110
    [ -f "$src/Cargo.toml" ] || die "no Cargo.toml in $ADDR: not a Rust project this script can build"

    say "$name: Rust toolchain"
    if grep -qsE '^[[:space:]]*path[[:space:]]*=' "$src/rust-toolchain.toml" "$src/rust-toolchain"; then
        die "the fork names a compiler folder of its own (rust-toolchain: path): not built"
    fi
    # what rust-toolchain.toml asks for, from Rust's own servers (only that file is read here; no code of the fork runs)
    (cd "$src" && rustup toolchain install --no-self-update >/dev/null 2>&1 && rustup target add "$TARGET" >/dev/null 2>&1 &&
        { rustup component add llvm-tools >/dev/null 2>&1 || true; }) ||
        die "could not install the Rust toolchain the fork asks for: run 'rustup toolchain install' in $src to see why"
    (cd "$src" && rustup show active-toolchain)

    say "$name: Rust packages"
    local locked=(); if [ -f "$src/Cargo.lock" ]; then locked=(--locked); fi
    box net "$dir" cargo fetch "${locked[@]}" || die "could not download the fork's Rust packages"
    local pkg bin pdir
    read -r pkg bin pdir < <(box offline "$dir" cargo metadata --no-deps --offline --format-version 1 | python3 -I -c "$PICK" "${PACKAGE:-$prog}") || true
    [ -n "${pkg:-}" ] || die "could not read the fork's workspace (cargo metadata)"
    [ "$pkg" != '?' ] || die "which program? This fork has: $bin. Say it with --package NAME"
    echo "program: $bin.exe (package $pkg)"
    if [ "$FETCH_ONLY" = 1 ]; then echo; echo "downloaded: $src   (build-fork.sh $id builds it)"; return; fi

    say "$name: build ($JOBS jobs, lowest priority; a first build takes about five minutes)"
    local feat=(); if [ -n "${FEATURES:-}" ]; then feat=(--features "$FEATURES"); fi
    box offline "$dir" nice -n 19 cargo xwin build --offline "${locked[@]}" --release --target "$TARGET" -p "$pkg" --bin "$bin" \
        "${feat[@]}" -j "$JOBS" 2>&1 | tee "$dir/build.log" || die "the build failed: see $dir/build.log"
    local exe=$src/target/$TARGET/release/$bin.exe files=("$bin.exe") d3d start=run prefix
    [ -f "$exe" ] || die "the build ended without $exe (see $dir/build.log)"

    # how the program is started: its own "play" when it has one (it sets everything itself), else "run <game> --execute";
    # and the first word of its settings (VICTORY_..., DARNER_...)
    # (a command named Play: looked for where the program's commands are listed, `enum Command`; a fork's launcher
    # window can have a button of that name without the program having the command. A program that lists its
    # commands under another name: anywhere in its source, as before)
    local cmds; cmds=$(grep -rlsE '^[[:space:]]*(pub(\([a-z]+\))?[[:space:]]+)?enum Command\b' "$pdir/src" || true)
    if [ -n "$cmds" ]; then
        if printf '%s\n' "$cmds" | xargs -r -d '\n' grep -qsE '^[[:space:]]*Play([[:space:]]*[{(,]|$)'; then start=play; fi
    elif grep -rqsE '^[[:space:]]*Play([[:space:]]*[{(,]|$)' "$pdir/src"; then start=play; fi
    prefix=$(grep -rhoE '"[A-Z][A-Z0-9]*_(STREAMLINE|DATA)_DIR"' "$src/crates" "$src/apps" "$pdir/src" 2>/dev/null | sort | uniq -c | sort -rn | sed -n '1s/.*"\([A-Z0-9]*\)_[A-Z]*_DIR"/\1/p')
    mkdir -p "$dir/bin"
    rm -f "$dir/bin/"*.exe
    cp -p "$exe" "$dir/bin/"
    if d3d=$(d3dcompiler); then cp -p "$d3d" "$dir/bin/d3dcompiler_47.dll"; files+=(d3dcompiler_47.dll)
    else echo "warning: Microsoft's d3dcompiler_47.dll could not be found or downloaded; under Proton the fork needs it beside its program" >&2; fi
    cat >"$dir/bin/BUILD.txt" <<EOF
fork: $name
id: $id
card: ${card:-any}
address: $ADDR
commit: $(git -C "$src" log -1 --format='%H')
commit date: $(git -C "$src" log -1 --format='%cs')
built: $(date '+%Y-%m-%d %H:%M')
exe: $bin.exe
start: $start
prefix: ${prefix:-VICTORY}
package: $pkg${FEATURES:+ (features $FEATURES)}
compiler: $(cd "$src" && rustc --version)
Built by build-fork.sh from the source as downloaded; nothing in it was changed.
EOF
    (cd "$dir/bin" && sha256sum "${files[@]}" >SHA256SUMS)
    say "$name: done"
    echo "built:   $dir/bin/$bin.exe  ($(du -h "$dir/bin/$bin.exe" | cut -f1)), started with: $bin.exe $([ "$start" = play ] && echo 'play <game>' || echo 'run <game> --execute')"
    echo "folder:  $(du -sh "$dir" | cut -f1) in $dir (source, packages and build output)"
    if [ -n "$INSTALL" ]; then install_into "$id" "$dir"; else echo "Not installed into PlayVice (--install FOLDER does that; pressing Play there does it too)."; fi
}
pick() {
    local id
    if [ -n "$(lookup "$1")" ]; then build "$1"
    elif is_address "$1"; then id=$(add_own "$1") || exit 1; build "$id"
    else die "'$1' is not a fork in the list and not an address (https://... or a git folder on this PC). build-fork.sh list shows the forks."
    fi
}
menu() {
    local ans
    echo "Forks build-fork.sh can build:"; show; echo
    printf 'Type a number or a name, or paste the address of your own fork (https://...). Enter alone stops: '
    read -r ans || exit 0
    ans=$(trim "$ans"); [ -n "$ans" ] || exit 0
    if [[ $ans =~ ^[0-9]+$ ]]; then ans=$(entries | sed -n "${ans}p" | cut -d'|' -f1); [ -n "$ans" ] || die "no fork with that number"; fi
    pick "$ans"
}

AT='' PACKAGE='' FEATURES='' FETCH_ONLY=0 NEWEST=0 REBUILD=0 INSTALL='' ADDR='' what=''
while [ "$#" -gt 0 ]; do
    case "$1" in
        --at) AT=${2:?--at needs a commit or tag}; shift 2 ;;
        --package) PACKAGE=${2:?--package needs a name}; shift 2 ;;
        --features) FEATURES=${2:?--features needs a list}; shift 2 ;;
        --install) INSTALL=$(realpath -m "${2:?--install needs the PlayVice folder}"); shift 2 ;;
        --fetch) FETCH_ONLY=1; shift ;;
        --newest) NEWEST=1; shift ;;
        --rebuild) REBUILD=1; shift ;;
        -h | --help) awk 'NR > 1 && /^#/ { sub(/^# ?/, ""); print; next } NR > 1 { exit }' "$0"; exit 0 ;;
        -*) die "unknown option $1 (build-fork.sh --help)" ;;
        *) [ -z "$what" ] || die "one fork at a time"; what=$1; shift ;;
    esac
done
case "$what" in
    '') if [ -t 0 ]; then menu; else show; fi ;;
    list) show ;;
    tools) tools; echo "build-fork: the tools are there." ;;
    *) pick "$what" ;;
esac
