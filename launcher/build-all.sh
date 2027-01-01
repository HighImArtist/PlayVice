#!/usr/bin/env bash
# build-all.sh: builds PlayVice and LarpCity into one package folder. You bring only your own copy of the game (the
# folder with game_scarlett_master.exe); PlayVice asks for it on its first start.
#
#   launcher/build-all.sh [package folder]                 everything; default folder: PlayVice/ beside this repository
#   launcher/build-all.sh --only NAME [--only NAME] [package folder]      only these parts, the rest is left as it is
#       NAME: launcher (PlayVice for Linux), launcher-windows, nvidia, and the cards, which are built only when named:
#             cnf-vodkac (Vodka Continued), cnf-suspect (Suspect Classic), pengvin (PengVIn, for AMD cards), leila
#
# install.sh uses "--only launcher --only nvidia": PlayVice itself, no card. Each card is then built the first time you
# press Play on it: PlayVice runs "--only <part>" of this script for LarpCity's cards, and build-fork.sh for a fork of
# your own.
#
# - LarpCity is compiled from its source at the exact commit in sources.txt (its Linux / Proton build, with its
#   replacement shaders). Nothing in its source is changed.
# - What cannot be built comes from its maker, each file checked against the SHA-256 in sources.txt: NVIDIA's Streamline
#   and DLSS, AMD's FidelityFX, Microsoft's d3dcompiler_47.dll, its Direct3D 12 runtime and its shader compiler dxc (a
#   tool of LarpCity's build).
# - PlayVice itself is built for Linux and Windows.
# A full first run downloads about 1 GB and compiles PlayVice (twice) and LarpCity: count on half an hour or more. Later runs
# reuse what they can (sources, downloads and build output in PLAY_WORK, default ~/.cache/play-build; about 25 GB).
# A package folder that already exists keeps its data/ (saves, caches, settings); its programs are replaced.
#
# Needs: git, curl, unzip, sha256sum, python3, clang and Rust through rustup (https://rustup.rs). cargo-xwin builds
# the Windows programs with clang and Rust's own LLVM tools. Rust's own parts (toolchains, cargo-xwin) are installed when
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
PARTS="launcher launcher-windows nvidia larp-release leila cnf-vodkac cnf-suspect pengvin"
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

say() { printf '\n== %s\n' "$*"; }
die() { printf 'build-all: %s\n' "$*" >&2; exit 1; }
need() { command -v "$1" >/dev/null 2>&1; }
src() {
    # the part larp-release: its source is larp's repository at the commit the environment names (see below)
    case "$1" in
        larp-release.git) echo "https://git.larpcity.xyz/larpcity/larp https://github.com/larpcity/larp" ;;
        larp-release.commit) echo "${PLAY_LARP_COMMIT:-}" ;;
        larp-release.package) echo larp ;;
        # the part leila: a release of Leila that came after sources.txt, when the environment names its commit
        leila-repo.commit) if [ -n "${PLAY_LEILA_COMMIT:-}" ]; then echo "$PLAY_LEILA_COMMIT"; else sed -n "s/^$1=//p" "$HERE/sources.txt" | head -n 1; fi ;;
        # the parts cnf-vodkac and cnf-suspect: a release that came after sources.txt, when the environment names it
        # (its commit, for the build record)
        cnf-vodkac.commit) if [ -n "${PLAY_VODKAC_COMMIT:-}" ]; then echo "$PLAY_VODKAC_COMMIT"; else sed -n "s/^$1=//p" "$HERE/sources.txt" | head -n 1; fi ;;
        cnf-suspect.commit) if [ -n "${PLAY_SUSPECT_COMMIT:-}" ]; then echo "$PLAY_SUSPECT_COMMIT"; else sed -n "s/^$1=//p" "$HERE/sources.txt" | head -n 1; fi ;;
        *) sed -n "s/^$1=//p" "$HERE/sources.txt" | head -n 1 ;;
    esac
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
missing=()
for t in git curl unzip sha256sum python3 clang; do need "$t" || missing+=("$t"); done
if ((${#missing[@]})); then
    hint="your system's package manager: git curl unzip python3 clang"
    if need apt-get; then hint="sudo apt-get install git curl unzip python3 clang"
    elif need dnf; then hint="sudo dnf install git curl unzip python3 clang"
    elif need pacman; then hint="sudo pacman -S --needed git curl unzip python clang"
    elif need zypper; then hint="sudo zypper install git curl unzip python3 clang"
    fi
    die "missing: ${missing[*]}. Install them with: $hint"
fi
need rustup || die "Rust is missing. Install it from https://rustup.rs (then open a new terminal), and run this again."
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

# ---------------------------------------------------------------- LarpCity, from its source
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

# cnf_layer KEY FOLDER NAME: larp from the source of KEY (sources.txt) as layers/FOLDER, with what its own package
# carries beside the program
cnf_layer() {
    local key=$1 folder=$2 name=$3 dir new
    d3dcompiler
    say "$name (from its source: the Linux / Proton build and its shaders)"
    larp "$key"
    dir="$WORK/src/$key"
    new="$OUT/layers/$folder.new"
    rm -rf -- "$new" && mkdir -p "$new/bin"
    beside "$dir" "$new/bin"
    cp "$dir/docs/controls.example.ini" "$new/"
    record "$new" "$name (Linux)" "$key" <<END
$name (LarpCity), the Linux / Proton build, from larp's source at the commit of its release.
Built as larp's own linux/build.sh builds it (RUSTFLAGS "-C target-cpu=x86-64-v3"): the program needs a processor with AVX2.
bin/shader-replace: larp's replacement shaders, compiled from the same source by Microsoft's dxc ($(basename "$(src dxc.url)")).
bin/dlss is NVIDIA's (its Streamline kit), bin/fsr AMD's, bin/D3D12 and d3dcompiler_47.dll Microsoft's: see sources.txt.
Not in here: Microsoft's Visual C++ runtime DLLs, which LarpCity's package has beside the program. Proton has its own.
END
    cp "$dir/target/$TARGET/release/larp.exe" "$new/bin/larp-linux.exe"
    rm -rf -- "${OUT:?}/layers/$folder" && mv "$new" "$OUT/layers/$folder"
}
# A release of larp that came after this script was written (the part larp-release, only when named; PlayVice finds
# such releases and starts this): larp at the commit PLAY_LARP_COMMIT, as layers/PLAY_LARP_FOLDER, built the way
# larp's own linux/build.sh builds it. A release that needs another recipe stops here with what could not be done.
if asked larp-release; then
    [[ "${PLAY_LARP_COMMIT:-}" =~ ^[0-9a-f]{40}$ ]] || die "larp-release: PLAY_LARP_COMMIT has to name a commit (40 hex digits)"
    [[ "${PLAY_LARP_FOLDER:-}" =~ ^cnf-[a-z0-9-]{1,40}$ ]] || die "larp-release: PLAY_LARP_FOLDER has to name the card's folder (cnf-...)"
    cnf_layer larp-release "$PLAY_LARP_FOLDER" "${PLAY_LARP_NAME:-LarpCity (a newer release)}"
fi

# released KEY: the file a fork's makers published for a release, in $WORK/dl; prints its path. The release sources.txt
# names is checked against the SHA-256 there. One that came after (TAG in the environment, see tag_of) is checked
# against the list of checksums its makers publish with it (SHA256SUMS.txt): that shows a broken download, and trusts
# the makers' own page for the rest.
released() {
    local key=$1 tag base sums name sum file
    base=$(src "$key.release"); tag=$(tag_of "$key"); name=$(src "$key.asset"); sum=$(src "$key.sha256")
    if [ "$tag" != "$(src "$key.tag")" ]; then
        sums=$(curl -fsSL --retry 3 "$base/$tag/SHA256SUMS.txt") || die "$key: no list of checksums at $base/$tag"
        read -r sum name < <(printf '%s\n' "$sums" | tr -d '\r*' | grep -E "^[0-9a-f]{64} +$(src "$key.match")\$" | head -n 1) || die "$key: $tag has no file this script knows"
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
# ready_layer KEY NAME EXE: a fork's own published Windows program as layers/KEY, unpacked into bin. Nothing is
# compiled and nothing in it is changed. What the build record says comes on stdin.
ready_layer() {
    local key=$1 name=$2 exe=$3 zip new f sl d3d12 said
    said=$(cat)
    for f in curl unzip; do need "$f" || die "missing: $f"; done
    d3dcompiler
    say "$name (its makers' own Windows program, checked)"
    zip=$(released "$key")
    new="$OUT/layers/$key.new"
    rm -rf -- "$new" && mkdir -p "$new/bin"
    unzip -qo "$zip" -d "$new/bin" || die "$key: could not unpack $zip"
    # (a link in it could point what is written beside it somewhere else)
    [ -z "$(find "$new/bin" -type l -print -quit)" ] || die "$key: there are links in $zip, which a release has no need for"
    [ -s "$new/bin/$exe" ] || die "$key: no $exe in $zip"
    # what the makers' launcher fetches beside the program, where the package has none of its own
    sl=; d3d12=
    if [ ! -f "$new/bin/dlss/nvngx_dlss.dll" ]; then
        sl=$(get streamline); mkdir -p "$new/bin/dlss"
        for f in nvngx_dlss.dll nvngx_dlssd.dll nvngx_dlssg.dll; do unzip -p "$sl" "bin/x64/$f" > "$new/bin/dlss/$f" || die "no $f in $sl"; done
    fi
    if [ ! -f "$new/bin/streamline/sl.interposer.dll" ]; then
        sl=$(get streamline); mkdir -p "$new/bin/streamline"
        for f in sl.interposer.dll sl.common.dll sl.dlss_g.dll sl.reflex.dll sl.pcl.dll nvngx_dlssg.dll; do
            unzip -p "$sl" "bin/x64/$f" > "$new/bin/streamline/$f" || die "no $f in $sl"
            check "$(src "streamline.$f.sha256")" "$new/bin/streamline/$f"
        done
        for f in license.txt 3rd-party-licenses.md; do unzip -p "$sl" "$f" > "$new/bin/streamline/$f" || die "no $f in $sl"; done
    fi
    [ -f "$new/bin/fsr/amd_fidelityfx_loader_dx12.dll" ] || fsr "$new/bin/fsr"
    if [ ! -f "$new/bin/D3D12/D3D12Core.dll" ]; then
        d3d12=$(get d3d12); mkdir -p "$new/bin/D3D12"
        unzip -p "$d3d12" build/native/bin/x64/D3D12Core.dll > "$new/bin/D3D12/D3D12Core.dll" || die "no D3D12Core.dll in $d3d12"
    fi
    cp "$d3d" "$new/bin/"
    record "$new" "$name" "$key" <<<"$said"
    rm -rf -- "${OUT:?}/layers/$key" && mv "$new" "$OUT/layers/$key"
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

# ---------------------------------------------------------------- Leila
# leila_layer: Leila's engine as layers/leila, made the way Leila's own engine/build.ps1 makes it: larp at the commit
# Leila's engine/BASE names, as a Windows checkout has it (CRLF line ends: Leila's patches were made on that),
# renamed by Leila's engine/rename.py, with Leila's engine/patches applied in order. Then built as larp is built here
# (cargo-xwin, the replacement shaders by dxc) with Leila's own build line (no processor flags), and given what a
# LarpCity package carries beside the program, plus SDL3.dll as Leila's build fetches it. Leila's launcher window is
# not built: PlayVice starts the engine as it starts a LarpCity card.
leila_layer() {
    local repo="$WORK/src/leila-repo" up="$WORK/src/leila-base" plain="$WORK/src/leila-plain" dir="$WORK/src/leila-engine"
    local base commit new tool p zip name="${PLAY_LEILA_NAME:-Leila 2.1.0}"
    d3dcompiler
    say "$name (larp at Leila's base commit, renamed, with Leila's patches; built from that source)"
    fetch leila-repo
    commit=$(src leila-repo.commit)
    [ -f "$repo/engine/BASE" ] && [ -f "$repo/engine/rename.py" ] || die "Leila: this release has no engine/BASE and engine/rename.py: it is made another way now"
    base=$(tr -d '[:space:]' < "$repo/engine/BASE")
    if [ -n "${PLAY_LEILA_COMMIT:-}" ]; then
        # a release that came after sources.txt was written: the larp commit it names itself
        [[ "$base" =~ ^[0-9a-f]{40}$ ]] || die "Leila's engine/BASE does not name a commit"
    else
        [ "$base" = "$(src leila-base.commit)" ] || die "Leila's engine/BASE ($base) is not the commit sources.txt names for leila-base"
    fi
    if [ "$(cat "$dir/.git/playvice-source" 2>/dev/null)" != "$commit" ]; then
        [ -d "$up/.git" ] || git init -q "$up"
        if ! git -C "$up" cat-file -e "$base^{commit}" 2>/dev/null; then
            local u got=
            for u in $(src leila-base.git); do
                git -C "$up" fetch -q --depth 1 "$u" "$base" && { got=1; break; }
            done
            [ -n "$got" ] || die "leila-base: commit $base is not at $(src leila-base.git)"
        fi
        rm -rf -- "$plain" "$dir"
        git -C "$up" worktree prune
        git -C "$up" -c core.autocrlf=true -c advice.detachedHead=false worktree add -q --force --detach "$plain" "$base"
        rm -f -- "$plain/.git"
        python3 -I "$repo/engine/rename.py" "$plain" "$dir" >&2 || die "Leila: its rename.py failed"
        rm -rf -- "$plain"
        git -C "$up" worktree prune
        git -C "$dir" init -q
        git -C "$dir" config core.autocrlf false
        git -C "$dir" config user.name leila
        git -C "$dir" config user.email leila@localhost
        git -C "$dir" config commit.gpgsign false
        git -C "$dir" add -A
        git -C "$dir" commit -q -m base
        for p in "$repo"/engine/patches/*.patch; do
            git -C "$dir" am -q --keep-cr --whitespace=nowarn "$p" >&2 || { git -C "$dir" am --abort; die "Leila: its patch $(basename "$p") did not apply"; }
        done
        printf '%s' "$commit" > "$dir/.git/playvice-source"
    fi
    toolchain "$dir"
    xwin
    tool=$(dxc)
    (cd "$dir" && env -u CARGO_FEATURE_PURE -u RUSTFLAGS DXC="$tool" LD_LIBRARY_PATH="$(dirname "$tool")/../lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" \
        nice -n "$NICE" cargo xwin build --release --locked -p leila --target "$TARGET" --xwin-arch x86_64 -j "$JOBS") >&2
    [ -s "$dir/target/$TARGET/release/leila.exe" ] || die "Leila: the build made no leila.exe"
    ls "$dir/target/shader-replace"/*.dxil >/dev/null 2>&1 || die "Leila: the build compiled no replacement shaders"
    new="$OUT/layers/leila.new"
    rm -rf -- "$new" && mkdir -p "$new/bin"
    beside "$dir" "$new/bin"
    zip=$(get sdl3)
    unzip -p "$zip" SDL3.dll > "$new/bin/SDL3.dll" || die "no SDL3.dll in $zip"
    check "$(src sdl3.dll.sha256)" "$new/bin/SDL3.dll"
    cp "$dir/LICENSE" "$new/LICENSE.txt"
    cp "$repo/LICENSE" "$OUT/licences/Leila-GPL-3.0.txt"
    record "$new" "$name" leila-repo <<END
$name: its engine, made as Leila's own engine/build.ps1 makes it.
The source is larp (https://git.larpcity.xyz/larpcity/larp) at commit $base, renamed by Leila's engine/rename.py, with the
$(ls "$repo"/engine/patches/*.patch | wc -l) patches of Leila's engine/patches (engine source commit $(git -C "$dir" rev-parse HEAD)).
It is larp's Windows line: larp's own Linux / Proton work is not in it. Under Proton it runs as a Windows program.
bin/shader-replace: the replacement shaders, compiled from the same source by Microsoft's dxc ($(basename "$(src dxc.url)")).
bin/dlss is NVIDIA's (its Streamline kit), bin/fsr AMD's, bin/D3D12 and d3dcompiler_47.dll Microsoft's, bin/SDL3.dll
from libsdl.org's release: see sources.txt. Leila's own launcher window (launcher/ of its source) is not built.
END
    cp "$dir/target/$TARGET/release/leila.exe" "$new/bin/leila.exe"
    rm -rf -- "${OUT:?}/layers/leila" && mv "$new" "$OUT/layers/leila"
}
# Leila (layers/leila): only when named. PLAY_LEILA_COMMIT names a release of Leila that came after sources.txt was
# written (PlayVice finds such releases and starts this), PLAY_LEILA_NAME what to call it.
if asked leila; then
    [ -z "${PLAY_LEILA_COMMIT:-}" ] || [[ "$PLAY_LEILA_COMMIT" =~ ^[0-9a-f]{40}$ ]] || die "leila: PLAY_LEILA_COMMIT has to name a commit (40 hex digits)"
    [ -z "${PLAY_LEILA_NAME:-}" ] || [[ "$PLAY_LEILA_NAME" =~ ^Leila\ [0-9A-Za-z.\ ]{1,30}$ ]] || die "leila: PLAY_LEILA_NAME has to be Leila and a version"
    leila_layer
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
    # (LarpCity built here is in the list below, from its BUILD.txt)
    has cnf-rc/bin/larp-linux.exe && echo "LarpCity release candidate   as released (https://git.larpcity.xyz/larpcity/larp/releases): layers/cnf-rc/SOURCE.txt"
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
