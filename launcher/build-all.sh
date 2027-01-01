#!/usr/bin/env bash
# build-all.sh: puts PlayVice and the programs of its cards into one package folder. You bring only your own copy of the game (the
# folder with game_scarlett_master.exe); PlayVice asks for it on its first start.
#
#   launcher/build-all.sh [package folder]                 everything; default folder: PlayVice/ beside this repository
#   launcher/build-all.sh --only NAME [--only NAME] [package folder]      only these parts, the rest is left as it is
#       NAME: launcher (PlayVice for Linux), launcher-windows, nvidia, and the cards, only when named: cnf-vodkac
#             (Vodka Continued), cnf-vodka092 and cnf-vodka (Vodka 0.9.2, 0.9.0), cnf-larpcity (LarpCity), cnf-suspect (Suspect Classic), leila,
#             pengvin (PengVIn, for AMD cards)
#
# install.sh uses "--only launcher --only nvidia": PlayVice itself, no card. Each card comes the first time you press Play
# on it: PlayVice runs "--only <part>" of this script for its own cards, and build-fork.sh for a fork of your own.
#
# - Most cards are the programs their makers publish, unchanged, checked against the SHA-256 in sources.txt. Vodka and
#   PengVIn are compiled from their source at the exact commit there. Nothing in a source is changed.
# - What goes beside them comes from its maker, each file checked the same way: NVIDIA's Streamline and DLSS, AMD's
#   FidelityFX, Microsoft's d3dcompiler_47.dll, its Direct3D 12 runtime and its shader compiler dxc (a tool of Vodka's
#   build).
# - PlayVice itself is built for Linux and Windows.
# Sources, downloads and build output stay in PLAY_WORK (default ~/.cache/play-build; up to 25 GB) for the next run.
# A package folder that already exists keeps its data/ (saves, caches, settings); its programs are replaced.
#
# A card that is only downloaded needs curl, unzip and sha256sum. A build needs them too, and git, python3, clang and Rust
# through rustup (https://rustup.rs): cargo-xwin builds the Windows programs with clang and Rust's own LLVM tools. Rust's own parts (toolchains, cargo-xwin) are installed when
# missing. Settings: JOBS (parallel compile jobs, default all threads), NICE (default 10: the desktop stays usable).
set -euo pipefail
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
REPO=$(cd "$HERE/.." && pwd)
ONLY=()
OUT=
while [ $# -gt 0 ]; do
    case "$1" in
        --only) [ $# -ge 2 ] || { echo "build-all: --only needs a name" >&2; exit 2; }; ONLY+=("$2"); shift 2 ;;
        -h | --help) sed -n '2,12p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'; exit 0 ;;
        -*) echo "build-all: unknown option $1" >&2; exit 2 ;;
        *) [ -z "$OUT" ] || { echo "build-all: one package folder, not two" >&2; exit 2; }; OUT=$1; shift ;;
    esac
done
OUT=$(realpath -m "${OUT:-$REPO/../PlayVice}")
PARTS="launcher launcher-windows nvidia cnf-vodkac cnf-vodka092 cnf-vodka cnf-larpcity cnf-suspect leila pengvin"
for o in "${ONLY[@]}"; do
    case " $PARTS " in *" $o "*) ;; *) echo "build-all: no part named $o (there are: $PARTS)" >&2; exit 2 ;; esac
done
# want NAME: is this part asked for (all of them without --only)
want() { [ ${#ONLY[@]} -eq 0 ] && return 0; local o; for o in "${ONLY[@]}"; do [ "$o" = "$1" ] && return 0; done; return 1; }
# asked NAME: named with --only (a part that is not in a full build)
asked() { local o; for o in "${ONLY[@]}"; do [ "$o" = "$1" ] && return 0; done; return 1; }
WORK=${PLAY_WORK:-${XDG_CACHE_HOME:-$HOME/.cache}/play-build}
JOBS=${JOBS:-$(nproc)}
NICE=${NICE:-10}
TARGET=x86_64-pc-windows-msvc
# blake3 in Rust instead of assembly that needs Microsoft's assembler (the same program either way)
export CARGO_FEATURE_PURE=1
# the sources are public: nobody is asked for an account
export GIT_TERMINAL_PROMPT=0 GIT_ASKPASS=

say() { printf '\n== %s\n' "$*"; }
die() { printf 'build-all: %s\n' "$*" >&2; exit 1; }
need() { command -v "$1" >/dev/null 2>&1; }
src() {
    # a release that came after sources.txt: the environment names it (its commit, for the build record)
    local given=${1%.commit}; given="PLAY_${given#cnf-}_COMMIT"; given=${given^^}
    case "$1" in
        cnf-vodkac.commit | cnf-larpcity.commit | cnf-suspect.commit | leila.commit)
            [[ "${!given:-}" =~ ^[0-9a-f]{40}$ ]] && { echo "${!given}"; return; } ;;
    esac
    sed -n "s/^$1=//p" "$HERE/sources.txt" | head -n 1
}

case "$OUT" in / | "$HOME" | "$REPO" | "$HERE") die "not a package folder: $OUT" ;; esac
mkdir -p "$WORK/src" "$WORK/dl" "$OUT/layers" "$OUT/licences" "$OUT/data/logs"

# ---------------------------------------------------------------- tools
say "Tools"
PATH="${CARGO_HOME:-$HOME/.cargo}/bin:$PATH"
# clang and the linker where they are not system packages: PLAY_TOOL_PATH, folders separated by colons (the default is
# this project's own PC; a folder is used only when it is there)
IFS=: read -r -a tool_path <<<"${PLAY_TOOL_PATH:-$HOME/.playvice-tools/toolchain/root/usr/lib/llvm-21/bin:$HOME/.playvice-tools/linker-shim}"
for d in "${tool_path[@]}"; do if [ -d "$d" ]; then PATH="$d:$PATH"; fi; done
# clang can live only in LLVM's own folder
need clang || for d in /usr/lib/llvm-*/bin /usr/lib64/llvm*/bin /opt/llvm*/bin; do
    [ -x "$d/clang" ] && { PATH="$PATH:$d"; break; }
done
# a run that only downloads what makers publish needs no compiler
tools="git curl unzip sha256sum python3 clang" READY=
if [ ${#ONLY[@]} -gt 0 ]; then
    READY=1
    for o in "${ONLY[@]}"; do case "$o" in nvidia | cnf-vodkac | cnf-larpcity | cnf-suspect | leila) ;; *) READY= ;; esac; done
fi
[ -z "$READY" ] || tools="curl unzip sha256sum"
missing=()
for t in $tools; do need "$t" || missing+=("$t"); done
if ((${#missing[@]})); then
    tools=${tools/sha256sum/}
    hint="your system's package manager: $tools"
    if need apt-get; then hint="sudo apt-get install $tools"
    elif need dnf; then hint="sudo dnf install $tools"
    elif need pacman; then hint="sudo pacman -S --needed ${tools/python3/python}"
    elif need zypper; then hint="sudo zypper install $tools"
    fi
    die "missing: ${missing[*]}. Install them with: $hint"
fi
[ -n "$READY" ] || need rustup || die "Rust is missing. Install it from https://rustup.rs (then open a new terminal), and run this again."
# a Rust toolchain for a source folder, as its rust-toolchain.toml names it, with the Windows target
toolchain() {
    local ch
    # (a source checked out with Windows line ends has a carriage return after the name)
    ch=$(sed -n 's/^channel *= *"\(.*\)"/\1/p' "$1/rust-toolchain.toml" 2>/dev/null | tr -d '\r' | head -n 1)
    ch=${ch:-stable}
    rustup toolchain list | grep -q "^$ch" || rustup toolchain install "$ch" --profile minimal
    rustup target add --toolchain "$ch" "$TARGET" >/dev/null
    rustup component add --toolchain "$ch" llvm-tools >/dev/null   # cargo-xwin's llvm-lib and llvm-ar
}
# cargo-xwin finds clang-cl, llvm-lib and lld-link itself (from clang, llvm-tools and Rust's own lld); it is
# installed when the first Windows program is built
xwin() { need cargo-xwin || { say "Installing cargo-xwin"; cargo install --locked cargo-xwin >&2; }; }
export PATH

# ---------------------------------------------------------------- sources and downloads
# fetch NAME [keep]: the fork's source at its commit, in $WORK/src/NAME
fetch() {
    local name=$1 commit dir u ok=
    commit=$(src "$name.commit")
    dir="$WORK/src/$name"
    [ -d "$dir/.git" ] || git init -q "$dir"
    if ! git -C "$dir" cat-file -e "$commit^{commit}" 2>/dev/null; then
        for u in $(src "$name.git"); do
            git -C "$dir" fetch -q --depth 1 "$u" "$commit" && { ok=1; break; }
        done
        [ -n "$ok" ] || die "$name: commit $commit is not at $(src "$name.git")"
    fi
    git -C "$dir" -c advice.detachedHead=false checkout -q --force "$commit"
    # a source that builds inside its own folder (LarpCity) keeps what git is told to pass over: its build output
    if [ "${2:-}" = keep ]; then git -C "$dir" clean -qfd; else git -C "$dir" clean -qfdx; fi
}
# get KEY: the file at KEY.url in $WORK/dl, checked against KEY.sha256 (when sources.txt has one); prints its path
get() {
    local url sum file
    url=$(src "$1.url")
    sum=$(src "$1.sha256")
    file="$WORK/dl/$(basename "$url")"
    if [ -f "$file" ] && { [ -z "$sum" ] || echo "$sum  $file" | sha256sum -c --status; }; then
        printf '%s\n' "$file"
        return
    fi
    curl -fL --retry 3 --progress-bar -o "$file.part" "$url" >&2 || die "$1: could not download $url"
    mv "$file.part" "$file"
    [ -z "$sum" ] || echo "$sum  $file" | sha256sum -c --status || { rm -f "$file"; die "$1: $url is not the file sources.txt names (SHA-256)"; }
    printf '%s\n' "$file"
}
# check SHA256 FILE
check() { echo "$1  $2" | sha256sum -c --status || die "$2 is not the file sources.txt names (SHA-256)"; }

# ---------------------------------------------------------------- what goes beside a program
d3d="$WORK/dl/d3dcompiler_47.dll"
D3D_DONE=
# d3dcompiler: Microsoft's d3dcompiler_47.dll in $d3d, checked (fetched once)
d3dcompiler() {
    [ -z "$D3D_DONE" ] || return 0
    say "d3dcompiler_47.dll (Microsoft, Windows SDK)"
    if ! { [ -f "$d3d" ] && echo "$(src d3dcompiler.dll.sha256)  $d3d" | sha256sum -c --status; }; then
        local pkg entry
        pkg=$(get d3dcompiler)
        entry=$(unzip -Z1 "$pkg" | grep -i 'Redist/D3D/x64/d3dcompiler_47.dll$' | head -n 1)
        [ -n "$entry" ] || die "no d3dcompiler_47.dll in $pkg"
        unzip -p "$pkg" "$entry" > "$d3d"
    fi
    check "$(src d3dcompiler.dll.sha256)" "$d3d"
    D3D_DONE=1
}

# fsr DIR: AMD's three FidelityFX DLLs and their licence into DIR, from AMD's SDK, each checked
fsr() {
    local dir=$1 base n f file u
    base=$(src fsr.base)
    mkdir -p "$dir" "$WORK/dl/fsr"
    for n in loader framegeneration upscaler license; do
        f="amd_fidelityfx_${n}_dx12.dll"; [ "$n" = license ] && f=license.md
        file="$WORK/dl/fsr/$f"
        if ! { [ -f "$file" ] && echo "$(src "fsr.$n.sha256")  $file" | sha256sum -c --status; }; then
            if [ "$n" = license ]; then u="$base/docs/$f"; else u="$base/signedbin/$f"; fi
            curl -fL --retry 3 --progress-bar -o "$file.part" "$u" >&2 || die "AMD FidelityFX: could not download $u"
            mv "$file.part" "$file"
        fi
        check "$(src "fsr.$n.sha256")" "$file"
        if [ "$n" = license ]; then cp "$file" "$dir/LICENSE.md"; else cp "$file" "$dir/"; fi
    done
    cp "$WORK/dl/fsr/license.md" "$OUT/licences/AMD-FidelityFX.txt"
}
# record FOLDER NAME KEY: FOLDER/BUILD.txt for the fork built from KEY of sources.txt; more lines come on stdin
record() {
    {
        printf 'fork: %s\naddress: %s\ncommit: %s\nbuilt: %s on Linux by build-all.sh\n' "$2" "$(src "$3.git" | cut -d' ' -f1)" "$(src "$3.commit")" "$(date +%Y-%m-%d)"
        cat
    } > "$1/BUILD.txt"
}

# dxc: Microsoft's shader compiler for Linux, unpacked once; prints the program's path
dxc() {
    local dir="$WORK/dl/dxc-$(src dxc.sha256 | cut -c1-12)" pkg
    if [ ! -x "$dir/bin/dxc" ]; then
        pkg=$(get dxc)
        rm -rf -- "$dir.new" && mkdir -p "$dir.new"
        tar -xzf "$pkg" -C "$dir.new" || die "dxc: could not unpack $pkg"
        [ -f "$dir.new/bin/dxc" ] || die "dxc: no bin/dxc in $pkg"
        chmod +x "$dir.new/bin/dxc"
        rm -rf -- "$dir" && mv "$dir.new" "$dir"
    fi
    printf '%s\n' "$dir/bin/dxc"
}
# larp KEY: LarpCity from the source of KEY (sources.txt), the way larp's own linux/build.sh builds it: for a processor
# with AVX2 (x86-64-v3), without this script's CARGO_FEATURE_PURE, its replacement shaders compiled by dxc. larp builds
# inside its source folder: the program is then target/<target>/release/larp.exe there, the shaders target/shader-replace.
larp() {
    local key=$1 dir="$WORK/src/$1" tool commit bin
    commit=$(src "$key.commit")
    # the program's name: larp, or what a fork of larp calls it (KEY.bin)
    bin=$(src "$key.bin"); bin=${bin:-larp}
    fetch "$key" keep
    # compiled shaders of another commit do not stay
    [ "$(cat "$dir/target/.playvice-commit" 2>/dev/null)" = "$commit" ] || rm -rf -- "$dir/target/shader-replace"
    mkdir -p "$dir/target" && printf '%s' "$commit" > "$dir/target/.playvice-commit"
    toolchain "$dir"
    xwin
    tool=$(dxc)
    # C code that names a header of Windows with other capitals than the file has (KEY.case: Windows does not mind,
    # Linux does): a folder with a header of that name that includes the real one, shown to clang-cl in CL
    # KEY.cl: what clang-cl needs where Microsoft's compiler needs nothing (the words go into CL as they are)
    local h case="$WORK/case/$key" cl
    cl=$(src "$key.cl")
    rm -rf -- "$case"
    for h in $(src "$key.case"); do
        mkdir -p "$case" && printf '#include <%s>\n' "$(printf '%s' "$h" | tr '[:upper:]' '[:lower:]')" > "$case/$h"
    done
    if [ -d "$case" ]; then cl="-I$case${cl:+ $cl}"; fi
    # KEY.lto and KEY.units: the link-time optimisation and the number of codegen units of the release build, where
    # sources.txt names them (Vodka's own release script: one unit; its Cargo.toml has the rest)
    # KEY.pgo.url, KEY.pgo.sha256, KEY.pgo.commit: a profile of this program at that commit, measured in play
    # (profile-guided optimisation); used only for the commit it was measured on
    local units lto flags="-C target-cpu=x86-64-v3" profile
    units=$(src "$key.units"); lto=$(src "$key.lto")
    if [ -n "$(src "$key.pgo.url")" ] && [ "$(src "$key.pgo.commit")" = "$commit" ]; then
        profile=$(get "$key.pgo")
        flags="$flags -C profile-use=$profile"
    fi
    (cd "$dir" && env -u CARGO_FEATURE_PURE DXC="$tool" LD_LIBRARY_PATH="$(dirname "$tool")/../lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" \
        RUSTFLAGS="$flags" ${cl:+CL="$cl"} ${units:+CARGO_PROFILE_RELEASE_CODEGEN_UNITS="$units"} ${lto:+CARGO_PROFILE_RELEASE_LTO="$lto"} nice -n "$NICE" \
        cargo xwin build --release --locked -p larp --target "$TARGET" --xwin-arch x86_64 -j "$JOBS") >&2
    [ -s "$dir/target/$TARGET/release/$bin.exe" ] || die "$key: the build made no $bin.exe"
    ls "$dir/target/shader-replace"/*.dxil >/dev/null 2>&1 || die "$key: the build compiled no replacement shaders"
}

# beside SOURCE BIN: what LarpCity's own package carries beside the program, into BIN: the replacement shaders the
# build in SOURCE compiled, NVIDIA's DLSS from its Streamline kit, AMD's FidelityFX from AMD, Microsoft's Direct3D 12
# runtime (larp reads its version there) and its d3dcompiler_47.dll
beside() {
    local dir=$1 bin=$2 sl d3d12 entry f
    mkdir -p "$bin/dlss" "$bin/D3D12"
    cp -a "$dir/target/shader-replace" "$bin/shader-replace"
    find "$bin/shader-replace" -name '*.part' -delete
    sl=$(get streamline)
    for f in nvngx_dlss.dll nvngx_dlssd.dll nvngx_dlssg.dll; do
        entry=$(unzip -Z1 "$sl" | grep "bin/x64/$f\$" | head -n 1)
        [ -n "$entry" ] || die "no $f in $sl"
        unzip -p "$sl" "$entry" > "$bin/dlss/$f"
    done
    fsr "$bin/fsr"
    d3d12=$(get d3d12)
    for f in D3D12Core.dll d3d12SDKLayers.dll; do
        unzip -p "$d3d12" "build/native/bin/x64/$f" > "$bin/D3D12/$f" || die "no $f in $d3d12"
    done
    cp "$d3d" "$bin/"
}

# streamline DIR: NVIDIA's Streamline for DLSS frame generation into DIR, each file checked
streamline() {
    local dir=$1 sl f
    sl=$(get streamline); mkdir -p "$dir"
    for f in sl.interposer.dll sl.common.dll sl.dlss_g.dll sl.reflex.dll sl.pcl.dll nvngx_dlssg.dll; do
        unzip -p "$sl" "bin/x64/$f" > "$dir/$f" || die "no $f in $sl"
        check "$(src "streamline.$f.sha256")" "$dir/$f"
    done
    for f in license.txt 3rd-party-licenses.md; do unzip -p "$sl" "$f" > "$dir/$f" || die "no $f in $sl"; done
}

# Vodka (layers/cnf-vodka092, its last release, and layers/cnf-vodka, 0.9.0): only when named. A fork of larp for Windows and NVIDIA cards (github.com/skuza-oss/vodka,
# GPL-3.0-or-later; that address is offline, Vodka Continued's repository has its source), built from its source at the
# commit sources.txt names, the way its own scripts/build-release.ps1 builds its program: larp's recipe, the program
# named vodka.exe. Nothing in its source is changed. Its launcher window and its installer are not built, and what
# its launcher offers to download is not fetched, except what a LarpCity package carries beside the program.
for v in vodka092 vodka; do
    asked "cnf-$v" || continue
    name="Vodka $(src "$v.version")"
    d3dcompiler
    say "$name (from its source: the Windows program and its shaders)"
    larp "$v"
    dir="$WORK/src/$v"
    new="$OUT/layers/cnf-$v.new"
    rm -rf -- "$new" && mkdir -p "$new/bin"
    beside "$dir" "$new/bin"
    # No SDL3.dll beside it on Linux (build-all.ps1 puts it there on Windows): with it Vodka tells SDL to leave Sony's
    # controllers to its own reader, and a controller that is plugged in again during a game is then read by
    # neither. Without it Vodka reads XInput beside its own reader, as a LarpCity card does here, and Wine shows
    # the controller that came back there. Under Proton a PlayStation controller reaches Vodka's own reader anyway.
    # NVIDIA's Streamline, which Vodka's DLSS frame generation goes through
    streamline "$new/bin/streamline"
    record "$new" "$name" "$v" <<END
$name (github.com/skuza-oss/vodka), a fork of larp for Windows and NVIDIA cards, from its source at the commit of its release.
Built as its own scripts/build-release.ps1 builds its program (RUSTFLAGS "-C target-cpu=x86-64-v3", fat link-time
optimisation, one codegen unit): it needs a processor with AVX2.
bin/shader-replace: its replacement shaders, compiled from the same source by Microsoft's dxc ($(basename "$(src dxc.url)")).
bin/dlss and bin/streamline are NVIDIA's (its Streamline kit; DLSS frame generation goes through bin/streamline),
bin/fsr AMD's, bin/D3D12 and d3dcompiler_47.dll Microsoft's: see sources.txt. No SDL3.dll on Linux: controllers
come through XInput and Vodka's own reader of PlayStation controllers, as in a LarpCity card.
Vodka is made for Windows. Under Proton it is started the way a LarpCity card is; its makers do not support that.
Not in here: Vodka's launcher, and what that launcher downloads besides (MFG-Unlocker, XeSS).
END
    cp "$dir/target/$TARGET/release/vodka.exe" "$new/bin/vodka.exe"
    rm -rf -- "${OUT:?}/layers/cnf-$v" && mv "$new" "$OUT/layers/cnf-$v"
done

# ---------------------------------------------------------------- what makers publish
# released KEY [VARIANT]: the file a fork's makers published for a release, in $WORK/dl; prints its path. VARIANT: whose
# package of it (KEY.VARIANT.asset). The release sources.txt names is checked against the SHA-256 there. One that came
# after (TAG in the environment, see tag_of) is checked against the checksum its makers' page has for it (SHA256SUMS.txt,
# or GitHub's own): that shows a broken download, and trusts that page for the rest.
released() {
    local key=$1 of=$1${2:+.$2} tag base name sum file
    base=$(src "$key.release"); tag=$(tag_of "$key"); name=$(src "$of.asset"); sum=$(src "$of.sha256")
    if [ "$tag" != "$(src "$key.tag")" ]; then
        read -r sum name < <(sums "$base" "$tag" | grep -E "^[0-9a-f]{64} +$(src "$of.match")\$" | head -n 1) || die "$key: no checksum this script knows at $base/$tag"
    fi
    mkdir -p "$WORK/dl/$key-$tag"
    file="$WORK/dl/$key-$tag/$name"
    if ! { [ -f "$file" ] && echo "$sum  $file" | sha256sum -c --status; }; then
        curl -fL --retry 3 --progress-bar -o "$file.part" "$base/$tag/$name" >&2 || die "$key: could not download $base/$tag/$name"
        echo "$sum  $file.part" | sha256sum -c --status || { rm -f "$file.part"; die "$key: $name is not the file its SHA-256 names"; }
        mv "$file.part" "$file"
    fi
    printf '%s\n' "$file"
}
# sums BASE TAG: the checksums of a release's files, "SHA256  NAME" a line
sums() {
    local repo=${1#https://github.com/}
    curl -fsSL --retry 3 "$1/$2/SHA256SUMS.txt" 2>/dev/null | tr -d '\r*' && return
    [ "$repo" != "$1" ] || return 1
    # GitHub counts one for each file itself
    curl -fsSL --retry 3 "https://api.github.com/repos/${repo%/releases/download}/releases/tags/$2" | tr ',' '\n' |
        sed -nE 's/^.*"name": *"([0-9A-Za-z._-]+)".*$/n \1/p; s/^.*"digest": *"sha256:([0-9a-f]{64})".*$/d \1/p' |
        awk '$1 == "n" { name = $2 } $1 == "d" { print $2 "  " name }'
}
# tag_of KEY: the release of a fork this run takes: the one the environment names (PLAY_VODKAC_TAG), else sources.txt's
tag_of() {
    local given="PLAY_${1#cnf-}_TAG"; given=${given^^}; given=${!given:-}
    [ -z "$given" ] || [[ "$given" =~ ^[0-9A-Za-z.-]{1,60}$ ]] || die "$1: not a release's name: $given"
    printf '%s\n' "${given:-$(src "$1.tag")}"
}
# fork_name VARIABLE NAME KEY: what a release named by the environment is called, checked; else NAME and KEY's version
fork_name() {
    local given=${!1:-} name=$2 key=$3
    [ -n "$given" ] || { echo "$name $(src "$key.version")"; return; }
    [[ "$given" =~ ^"$name"\ [0-9A-Za-z.\ ]{1,30}$ ]] || die "$key: $1 has to be $name and a version"
    echo "$given"
}
# ready_layer KEY NAME EXE [VARIANT]: a fork's own published Windows program as layers/KEY, unpacked into bin (from the
# folder KEY.inside of its package). Nothing is compiled and nothing in it is changed. What the build record says comes on
# stdin.
ready_layer() {
    local key=$1 name=$2 exe=$3 pack new f sl d3d12 said in
    said=$(cat)
    for f in curl unzip; do need "$f" || die "missing: $f"; done
    d3dcompiler
    say "$name (its makers' own Windows program, checked)"
    pack=$(released "$key" "${4:-}")
    new="$OUT/layers/$key.new"
    rm -rf -- "$new" && mkdir -p "$new/bin"
    case "$pack" in
        *.zip) unzip -qo "$pack" -d "$new/bin" || die "$key: could not unpack $pack" ;;
        # Leila's one program, with the engine inside
        *) "$(playvice)" --unpack-leila "$pack" "$new/bin" || die "$key: could not take the engine out of $pack" ;;
    esac
    # (a link in it could point what is written beside it somewhere else)
    chmod -R u+rwX -- "$new/bin" && f=$(find "$new/bin" ! -type f ! -type d -print -quit) || die "$key: could not look through $pack"
    [ -z "$f" ] || die "$key: $pack holds more than files and folders, which a release has no need for"
    in=$(src "$key.inside")
    if [ -n "$in" ] && [ -d "$new/bin/$in" ]; then
        mv "$new/bin" "$new/package" && mv "$new/package/$in" "$new/bin"
        for f in LICENSE.txt THIRD-PARTY.txt BUILD.txt; do [ ! -f "$new/package/${in%/*}/$f" ] || cp "$new/package/${in%/*}/$f" "$new/MAKERS-$f"; done
        rm -rf -- "${new:?}/package"
    fi
    [ -s "$new/bin/$exe" ] || die "$key: no $exe in $pack"
    # what the makers' launcher fetches beside the program, where the package has none of its own
    if [ ! -f "$new/bin/dlss/nvngx_dlss.dll" ]; then
        sl=$(get streamline); mkdir -p "$new/bin/dlss"
        for f in nvngx_dlss.dll nvngx_dlssd.dll nvngx_dlssg.dll; do unzip -p "$sl" "bin/x64/$f" > "$new/bin/dlss/$f" || die "no $f in $sl"; done
    fi
    # (larp's Linux package has none: under Proton it takes DLSS's own frame generation)
    [ -f "$new/bin/streamline/sl.interposer.dll" ] || [ "$key" = cnf-larpcity ] || streamline "$new/bin/streamline"
    [ -f "$new/bin/fsr/amd_fidelityfx_loader_dx12.dll" ] || [ -d "$new/bin/amd" ] || fsr "$new/bin/fsr"
    if [ ! -f "$new/bin/D3D12/D3D12Core.dll" ]; then
        d3d12=$(get d3d12); mkdir -p "$new/bin/D3D12"
        unzip -p "$d3d12" build/native/bin/x64/D3D12Core.dll > "$new/bin/D3D12/D3D12Core.dll" || die "no D3D12Core.dll in $d3d12"
    fi
    cp "$d3d" "$new/bin/"
    record "$new" "$name" "$key" <<<"$said"
    rm -rf -- "${OUT:?}/layers/$key" && mv "$new" "$OUT/layers/$key"
}
# playvice: PlayVice's own program: the one that started this script, else the package's
playvice() {
    local p
    for p in "${PLAY_EXE:-}" "$OUT/PlayVice"; do if [ -x "$p" ]; then printf '%s\n' "$p"; return; fi; done
    die "no PlayVice in $OUT: build the part launcher first"
}
# Vodka Continued (layers/cnf-vodkac): only when named. Vodka, a fork of larp, kept going by others after its maker
# stopped (GPL-3.0-or-later): the program its makers publish, of the release sources.txt names or the one in
# PLAY_VODKAC_TAG (a release that came after).
if asked cnf-vodkac; then
    name=$(fork_name PLAY_VODKAC_NAME "Vodka Continued" cnf-vodkac)
    # No SDL3.dll beside it on Linux (build-all.ps1 puts it there on Windows): with it Vodka tells SDL to leave Sony's
    # controllers to its own reader, and a controller that is plugged in again during a game is then read by
    # neither. Without it Vodka reads XInput beside its own reader, as a LarpCity card does here.
    ready_layer cnf-vodkac "$name" vodka-continued.exe <<END
$name (git.gtahub.st/ClemEsBot1/vodka-continued), Vodka kept going: the Windows program its makers published, unchanged.
Release $(tag_of cnf-vodkac). It needs a processor with AVX2. Its source is at the address and commit above.
bin/dlss and bin/streamline are NVIDIA's (its Streamline kit), bin/fsr AMD's, bin/D3D12 and d3dcompiler_47.dll
Microsoft's: see sources.txt. No SDL3.dll on Linux: controllers come through XInput and its own reader.
PlayVice starts vodka-continued.exe itself (its renderer Legacy), not its launcher and not its native renderer.
END
fi
# Suspect Classic (layers/cnf-suspect): only when named. The engine of VIctory Suspect (GPL-3.0-or-later), a fork of
# larp by way of larp-more-better: the package its makers publish, with NVIDIA's, AMD's and Microsoft's files in it.
if asked cnf-suspect; then
    name=$(fork_name PLAY_SUSPECT_NAME "VIctory Suspect" cnf-suspect)
    ready_layer cnf-suspect "$name" suspect-classic.exe <<END
$name (github.com/DKSus17/Suspect): the engine Suspect Classic its makers published, unchanged.
Release $(tag_of cnf-suspect). It needs a processor with AVX2. Its source is the folder engine at the address above.
Everything in bin is from that package, d3dcompiler_47.dll (Microsoft's, see sources.txt) is not.
Not in here: its launcher, and its second engine, Suspect Native.
END
fi

# LarpCity (layers/cnf-larpcity): only when named. larp itself (GPL-3.0-or-later): its makers' package for Linux.
if asked cnf-larpcity; then
    name=$(fork_name PLAY_LARPCITY_NAME LarpCity cnf-larpcity)
    ready_layer cnf-larpcity "$name" larp.exe linux <<END
$name (git.larpcity.xyz/larpcity/larp): the Windows program of its makers' Linux / Proton package, unchanged.
Release $(tag_of cnf-larpcity). It needs a processor with AVX2. Its source is at the address and commit above.
Everything in bin is from that package, d3dcompiler_47.dll (Microsoft's, see sources.txt) is not.
Not in here: its launcher and its scripts.
END
fi
# Leila (layers/leila): only when named. Her engine, larp renamed with Leila's patches (GPL-3.0-or-later), out of the one
# program her maker publishes.
if asked leila; then
    name=$(fork_name PLAY_LEILA_NAME Leila leila)
    ready_layer leila "$name" leila.exe <<END
$name (github.com/tshadofr/Leila): the engine inside the program her maker published, unchanged.
Release $(tag_of leila). Its source is at the address and commit above.
bin/amd (AMD's FidelityFX), bin/D3D12 (Microsoft's) and bin/SDL3.dll come out of that program too. bin/dlss and
bin/streamline are NVIDIA's (its Streamline kit), d3dcompiler_47.dll Microsoft's: see sources.txt.
Not in here: Leila's own launcher window.
END
fi

# ---------------------------------------------------------------- PengVIn
# PengVIn (layers/pengvin): only when named. A Linux program of its own (no Proton), for AMD cards: built the way its own
# install.sh builds it, at the commit sources.txt names. That script reads its releases over Radicle, signed; here the
# commit is named, so what is fetched is that source or nothing. The graphics driver and the upscalers it needs are
# set up in its own window, which PlayVice opens.
if asked pengvin; then
    say "PengVIn $(src pengvin.version) (from its source: a Linux program)"
    missing=()
    for t in cc glslangValidator; do need "$t" || missing+=("$t"); done
    if ((${#missing[@]})); then
        hint="a C compiler and glslang"
        if need apt-get; then hint="sudo apt-get install build-essential glslang-tools"
        elif need dnf; then hint="sudo dnf install gcc glslang"
        elif need pacman; then hint="sudo pacman -S --needed base-devel glslang"
        elif need zypper; then hint="sudo zypper install gcc glslang-devel"
        fi
        die "missing: ${missing[*]}. Install them with: $hint"
    fi
    fetch pengvin keep
    dir="$WORK/src/pengvin"
    ch=$(sed -n 's/^channel *= *"\(.*\)"/\1/p' "$dir/rust-toolchain.toml" | head -n 1)
    rustup toolchain list | grep -q "^${ch:-stable}" || rustup toolchain install "${ch:-stable}" --profile minimal
    (cd "$dir" && env -u CARGO_FEATURE_PURE -u CARGO_TARGET_DIR nice -n "$NICE" cargo build --release --locked -p pengvin -j "$JOBS") >&2
    [ -s "$dir/target/release/pengvin" ] || die "pengvin: the build made no program"
    new="$OUT/layers/pengvin.new"
    rm -rf -- "$new" && mkdir -p "$new/bin"
    cp "$dir/LICENSE" "$new/LICENSE.txt"
    cp "$dir/THIRD-PARTY.md" "$new/"
    record "$new" "PengVIn $(src pengvin.version)" pengvin <<END
PengVIn $(src pengvin.version), a Linux program for AMD cards (RDNA 2, 3 and 4), from its source, unchanged.
Its source is on Radicle (rad:z2K8fticzSEZb5PF9YDFk2GHY3V3b). Built as its own install.sh builds it: cargo build --release -p pengvin.
Not in here: the graphics driver and the upscalers it sets up in its own window.
END
    cp "$dir/target/release/pengvin" "$new/bin/pengvin"
    rm -rf -- "${OUT:?}/layers/pengvin" && mv "$new" "$OUT/layers/pengvin"
fi

# ---------------------------------------------------------------- NVIDIA's files
if want nvidia; then
    say "NVIDIA Streamline and DLSS"
    sl=$(get streamline)
    rm -rf -- "$OUT/nvidia.new" && mkdir -p "$OUT/nvidia.new"
    for f in sl.interposer.dll sl.common.dll sl.dlss.dll sl.dlss_g.dll sl.reflex.dll sl.pcl.dll nvngx_dlss.dll nvngx_dlssg.dll; do
        entry=$(unzip -Z1 "$sl" | grep "bin/x64/$f\$" | head -n 1)
        [ -n "$entry" ] || die "no $f in $sl"
        unzip -p "$sl" "$entry" > "$OUT/nvidia.new/$f"
    done
    unzip -Z1 "$sl" | grep -iE '(^|/)license\.txt$|bin/x64/.*license.*\.txt$' | while read -r entry; do
        unzip -p "$sl" "$entry" > "$OUT/licences/NVIDIA-$(basename "$entry")"
    done
    rm -rf -- "$OUT/nvidia" && mv "$OUT/nvidia.new" "$OUT/nvidia"
fi

# ---------------------------------------------------------------- PlayVice
export CARGO_TARGET_DIR="$WORK/target/play"
# the program does not carry the folders of the PC it was built on: its own source, cargo's and the build folder
# get a plain name (the last one that fits a path wins, so the wider ones come first)
remap() {
    local flags="" pair
    for pair in "$HOME=~" "${CARGO_HOME:-$HOME/.cargo}=cargo" "$WORK=build" "$REPO=playvice"; do
        flags="$flags${flags:+, }'--remap-path-prefix=$pair'"
    done
    printf 'target.%s.rustflags=[%s]' "$1" "$flags"
}
if want launcher; then
    say "PlayVice (Linux)"
    toolchain "$HERE"
    (cd "$HERE" && nice -n "$NICE" cargo build --release --locked --config "$(remap "$(rustc -vV | sed -n 's/^host: //p')")" -j "$JOBS") >&2
    # a new file moved over the old one: a PlayVice that is running keeps its own
    cp "$CARGO_TARGET_DIR/release/playvice" "$OUT/PlayVice.new" && mv "$OUT/PlayVice.new" "$OUT/PlayVice"
    "$OUT/PlayVice" --icon "$OUT/icon.png"
fi
if want launcher-windows; then
    say "PlayVice (Windows)"
    toolchain "$HERE"
    xwin
    (cd "$HERE" && nice -n "$NICE" cargo xwin build --release --locked --config "$(remap "$TARGET")" --target "$TARGET" -j "$JOBS") >&2
    cp "$CARGO_TARGET_DIR/$TARGET/release/playvice.exe" "$OUT/PlayVice.exe"
fi
cp "$HERE/PACKAGE-README.txt" "$OUT/README.txt"
cp "$REPO/LICENSE" "$OUT/licences/GPL-3.0.txt"
for f in michroma coveredbyyourgrace barlow; do cp "$HERE/assets/OFL-$f.txt" "$OUT/licences/Font-$f-OFL.txt"; done
# the way back to this repository: PlayVice builds a fork that is not in the package yet with its scripts
[ -e "$OUT/source" ] || [ -L "$OUT/source" ] || ln -s "$REPO" "$OUT/source"

# SOURCES.txt: what is in the package now and where it comes from
has() { [ -e "$OUT/layers/$1" ]; }
{
    echo "Where each program in this package comes from (written by build-all.sh on $(date +%Y-%m-%d))."
    echo "The forks and PlayVice are GPL-3.0-or-later (licences/GPL-3.0.txt): whoever has a program may ask for its source."
    echo
    echo "PlayVice             launcher/ of the PlayVice repository, commit $(git -C "$REPO" rev-parse HEAD 2>/dev/null || echo unknown)"
    # the forks of forks.txt and your own, as build-fork.sh built them
    for b in "$OUT"/layers/*/BUILD.txt; do
        [ -f "$b" ] && grep -q '^address:' "$b" || continue
        printf '%-20s %s  %s\n' "$(sed -n 's/^fork: *//p' "$b")" "$(sed -n 's/^address: *//p' "$b")" "$(sed -n 's/^commit: *//p' "$b")"
    done
    echo
    echo "Not built here:"
    echo "nvidia/                    NVIDIA's Streamline and DLSS: $(src streamline.url) (licences/NVIDIA-*)"
    echo "*/d3dcompiler_47.dll       Microsoft's, from $(src d3dcompiler.url)"
    echo "layers/*/bin/fsr           AMD's FidelityFX DLLs: $(src fsr.base) (licences/AMD-FidelityFX.txt)"
    echo "layers/*/bin/dlss          NVIDIA's DLSS, from the same Streamline kit"
    echo "layers/*/bin/D3D12         Microsoft's Direct3D 12 runtime: $(src d3d12.url)"
    echo "fonts inside PlayVice      Michroma, Covered By Your Grace and Barlow (licences/Font-*-OFL.txt)"
} > "$OUT/SOURCES.txt"

say "Done"
if [ ${#ONLY[@]} -eq 0 ]; then
    du -sh "$OUT"
    echo "Start it with: $OUT/PlayVice   (Windows: PlayVice.exe). Pick your game folder the first time."
fi
