# build-all.ps1: puts PlayVice and the programs of its cards into one package folder, on Windows. You bring only your own copy of the
# game (the folder with game_scarlett_master.exe); PlayVice asks for it on its first start.
#
#   build-all.cmd [package folder]                      everything; default folder: PlayVice\ beside this repository
#   build-all.cmd -Only NAME[,NAME] [package folder]    only these parts, the rest is left as it is
#       NAME: launcher (PlayVice itself), nvidia, and the cards, only when named, never in a full build:
#             cnf-vodkac (Vodka Continued), cnf-larpcity (LarpCity), cnf-suspect (Suspect Classic), leila and wingvin
#             (WingVIn, for AMD cards), which are their makers' own programs, downloaded and checked: no Git, Rust or
#             compiler is needed for them; cnf-vodka092 and cnf-vodka (Vodka 0.9.2 and 0.9.0), which are built from their source
#   -NoAsk     never ask anything: when a tool is missing it stops and says so (PlayVice starts it this way)
#   JOBS=6     (environment) parallel compile jobs; without it the compiler takes every thread. PlayVice passes the
#              number of its THIS PC box.
#   PLAY_CARD  (environment) amd, arc or nvidia: which of LarpCity's packages to take; without it the card is looked up.
#              PlayVice passes the card it found.
#   (or: powershell -ExecutionPolicy Bypass -File build-all.ps1 ...)
#
# install.cmd in the repository's folder runs "-Only launcher,nvidia" of this into %USERPROFILE%\Games\PlayVice and
# adds the shortcuts: PlayVice itself, no card. A card comes the first time you press Play on it: PlayVice runs
# "-Only <part>" of this script for its own cards, and build-fork.ps1 for a fork of your own.
#
# - Most cards are the programs their makers publish, unchanged, checked against the SHA-256 in sources.txt. Vodka is
#   compiled from its source at the exact commit there. Nothing in its source is changed.
# - What goes beside them comes from its maker, each file checked the same way: NVIDIA's Streamline and DLSS, AMD's
#   FidelityFX, Microsoft's Direct3D 12 runtime.
# Sources, downloads and build output stay in PLAY_WORK (default %LOCALAPPDATA%\play-build) for the next run.
# A package folder that already exists keeps its data\ (saves, caches, settings); its programs are replaced.
#
# PlayVice itself and a card that is built need Git, Rust (rustup) and Visual Studio's C++ Build Tools; it offers to install
# what is missing with winget.
param(
    [Parameter(Position = 0)][string]$Out,
    [string[]]$Only,
    [switch]$NoAsk
)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'   # Invoke-WebRequest is many times faster without its progress bar
$Here = $PSScriptRoot
$Repo = Split-Path -Parent $Here
function Die($t) { Write-Host "build-all: $t" -ForegroundColor Red; exit 1 }
. (Join-Path $Here 'win-tools.ps1')
# PLAY_PS_TEST: this script's own steps tried on Linux (PowerShell 7 with cargo-xwin); not a way to build there
if (-not $OnWindows -and -not $env:PLAY_PS_TEST) { Die 'this is the Windows script. On Linux: build-all.sh' }
if (-not $Out) { $Out = Join-Path (Split-Path -Parent $Repo) 'PlayVice' }
$Out = [IO.Path]::GetFullPath($Out)
$Work = if ($env:PLAY_WORK) { $env:PLAY_WORK } else { Join-Path $env:LOCALAPPDATA 'play-build' }
$Parts = 'launcher', 'nvidia', 'cnf-vodkac', 'cnf-vodka092', 'cnf-vodka', 'cnf-larpcity', 'cnf-suspect', 'leila', 'wingvin'
# the parts that only download and check what makers publish
$Ready = 'nvidia', 'cnf-vodkac', 'cnf-larpcity', 'cnf-suspect', 'leila', 'wingvin'
# "-Only a,b" arrives as one word when the script is started with -File
$Only = @($Only | ForEach-Object { "$_" -split ',' } | ForEach-Object { $_.Trim() } | Where-Object { $_ })
foreach ($o in $Only) { if ($Parts -cnotcontains $o) { Die "no part named $o (there are: $($Parts -join ', '))" } }
# Want NAME: is this part asked for (all of them without -Only)
function Want($n) { (-not $Only.Count) -or ($Only -ccontains $n) }
# the sources are public: nobody is asked for an account
$env:GIT_TERMINAL_PROMPT = '0'
$env:GCM_INTERACTIVE = 'never'
$env:CARGO_FEATURE_PURE = '1'   # blake3 in Rust instead of assembly (the same program either way)
$Jobs = @()
if ($env:JOBS -match '^[0-9]+$') { $Jobs = @('-j', "$($env:JOBS)") }
# compile below normal priority: the PC stays usable (lowest when PlayVice started it: a game may follow)
try { (Get-Process -Id $PID).PriorityClass = $(if ($NoAsk) { 'Idle' } else { 'BelowNormal' }) } catch { }
Add-Type -AssemblyName System.IO.Compression.FileSystem

$Sources = @{}
foreach ($line in [IO.File]::ReadAllLines((Join-Path $Here 'sources.txt'))) {
    if ($line -match '^([^#=\s][^=]*)=(.*)$') { $Sources[$Matches[1]] = $Matches[2] }
}
# a release that came after sources.txt: the environment names it (its commit, for the build record)
foreach ($k in 'cnf-vodkac', 'cnf-larpcity', 'cnf-suspect', 'leila') {
    $c = [Environment]::GetEnvironmentVariable("PLAY_$(($k -replace '^cnf-', '').ToUpperInvariant())_COMMIT")
    if ($c -match '^[0-9a-f]{40}$') { $Sources["$k.commit"] = $c }
}
function Src($k) { $Sources[$k] }
if ($Out -in @([IO.Path]::GetPathRoot($Out), $env:USERPROFILE, $Repo, $Here)) { Die "not a package folder: $Out" }
$lic = P $Out 'licences'
New-Item -ItemType Directory -Force (P $Work 'src'), (P $Work 'dl'), (P $Out 'layers'), $lic, (P $Out 'data' 'logs') | Out-Null

# ---------------------------------------------------------------- tools
if (-not $Only.Count -or @($Only | Where-Object { $Ready -cnotcontains $_ }).Count) {
    Say 'Tools'
    Need-Tools (-not $NoAsk)
}

# ---------------------------------------------------------------- sources and downloads
# git as it is on this PC, but the files come out as the fork wrote them (not with Windows line ends)
function Src-Git([string[]]$A) { Run 'git' (@('-c', 'core.autocrlf=false', '-c', 'core.longpaths=true', '-c', 'advice.detachedHead=false') + $A) }
# Fetch NAME [KEEP]: the fork's source at its commit; gives its folder. With KEEP, what git is told to pass over stays
# (the build output of a source that builds inside its own folder: LarpCity).
function Fetch($name, [bool]$Keep = $false) {
    $commit = Src "$name.commit"
    $dir = P $Work 'src' $name
    if (-not (Test-Path (Join-Path $dir '.git'))) { Src-Git @('init', '-q', $dir) }
    Read-Out 'git' @('-C', $dir, 'rev-parse', '-q', '--verify', "$commit^{commit}") | Out-Null
    if ($LASTEXITCODE) {
        $ok = $false
        foreach ($u in (Src "$name.git") -split '\s+') {
            Src-Git @('-C', $dir, 'fetch', '-q', '--depth', '1', $u, $commit)
            if (-not $LASTEXITCODE) { $ok = $true; break }
        }
        if (-not $ok) { Die "${name}: commit $commit is not at $(Src "$name.git")" }
    }
    Src-Git @('-C', $dir, 'checkout', '-q', '--force', $commit)
    if ($LASTEXITCODE) { Die "${name}: could not take commit $commit out of what was downloaded" }
    Src-Git @('-C', $dir, 'clean', $(if ($Keep) { '-qfd' } else { '-qfdx' }))
    $dir
}
function Get-Release($key) {
    $url = Src "$key.url"; $sum = Src "$key.sha256"
    $file = P $Work 'dl' ([IO.Path]::GetFileName($url))
    if ((Test-Path $file) -and ((-not $sum) -or (Sum $file) -eq $sum)) { return $file }
    Write-Host "  downloading $url"
    Invoke-WebRequest -UseBasicParsing -Uri $url -OutFile "$file.part"
    Move-Item -Force "$file.part" $file
    if ($sum -and (Sum $file) -ne $sum) { Remove-Item $file; Die "${key}: $url is not the file sources.txt names (SHA-256)" }
    $file
}
function Unzip-Entry($zip, $pattern, $dest) {
    $z = [IO.Compression.ZipFile]::OpenRead($zip)
    try {
        $e = $z.Entries | Where-Object { $_.FullName -match $pattern } | Select-Object -First 1
        if (-not $e) { Die "no $pattern in $zip" }
        [IO.Compression.ZipFileExtensions]::ExtractToFile($e, $dest, $true)
    } finally { $z.Dispose() }
}
# ---------------------------------------------------------------- what goes beside a program
# (a card's old folder is replaced only at the end: a run that fails leaves what was there)
# Fsr DIR: AMD's three FidelityFX DLLs and their licence into DIR, from AMD's SDK, each checked
function Fsr($dir) {
    $base = Src 'fsr.base'
    $dl = P $Work 'dl' 'fsr'
    New-Item -ItemType Directory -Force $dir, $dl | Out-Null
    foreach ($n in 'loader', 'framegeneration', 'upscaler', 'license') {
        $f = "amd_fidelityfx_${n}_dx12.dll"; $from = "$base/signedbin/$f"
        if ($n -eq 'license') { $f = 'license.md'; $from = "$base/docs/$f" }
        $file = Join-Path $dl $f
        $sum = Src "fsr.$n.sha256"
        if (-not ((Test-Path $file) -and (Sum $file) -eq $sum)) {
            Write-Host "  downloading $from"
            Invoke-WebRequest -UseBasicParsing -Uri $from -OutFile "$file.part"
            Move-Item -Force "$file.part" $file
        }
        if ((Sum $file) -ne $sum) { Remove-Item $file; Die "AMD FidelityFX: $from is not the file sources.txt names (SHA-256)" }
        if ($n -eq 'license') { Copy-Item $file (Join-Path $dir 'LICENSE.md') -Force; Copy-Item $file (Join-Path $lic 'AMD-FidelityFX.txt') -Force }
        else { Copy-Item $file $dir -Force }
    }
}
# Record FOLDER NAME KEY LINES: FOLDER\BUILD.txt for the fork built from KEY of sources.txt
function Record($folder, $name, $key, [string[]]$lines) {
    $t = @("fork: $name", "address: $(((Src "$key.git") -split '\s+')[0])", "commit: $(Src "$key.commit")", "built: $(Get-Date -Format yyyy-MM-dd) on Windows by build-all.ps1") + $lines
    Write-Text (Join-Path $folder 'BUILD.txt') (($t -join "`n") + "`n")
}
# Swap NEW OLD: the folder NEW takes the place of OLD
function Swap($new, $old) {
    if (Test-Path $old) { Remove-Item -Recurse -Force $old }
    Move-Item $new $old
}

# Card: amd, arc or nvidia, the package of LarpCity for this PC's card (nvidia's is also the one for any other card)
function Card {
    if ($env:PLAY_CARD -in 'amd', 'arc', 'nvidia') { return $env:PLAY_CARD }
    $names = ''
    try { $names = (@(Get-CimInstance Win32_VideoController | ForEach-Object { "$($_.Name)" }) -join ' | ') } catch { }
    if ($names -match 'NVIDIA|GeForce') { return 'nvidia' }
    if ($names -match 'AMD|Radeon') { return 'amd' }
    if ($names -match 'Intel.*\bArc\b') { return 'arc' }
    'nvidia'
}
# Larp KEY: LarpCity from the source of KEY (sources.txt), built as larp says for Windows (cargo build --release -p larp,
# without this script's CARGO_FEATURE_PURE); its build compiles the replacement shaders with dxc from the Windows SDK
# (DXC in the environment names another). larp builds inside its source folder: gives that folder; the program is then
# target\<target>\release\larp.exe there and the shaders target\shader-replace.
function Larp($key) {
    $commit = Src "$key.commit"
    $dir = Fetch $key $true
    $tdir = Join-Path $dir 'target'
    $mark = Join-Path $tdir '.playvice-commit'
    $had = ''
    if (Test-Path $mark) { $had = [IO.File]::ReadAllText($mark) }
    # compiled shaders of another commit do not stay
    if ($had -ne $commit -and (Test-Path (Join-Path $tdir 'shader-replace'))) { Remove-Item -Recurse -Force (Join-Path $tdir 'shader-replace') }
    New-Item -ItemType Directory -Force $tdir | Out-Null
    Write-Text $mark $commit
    Toolchain $dir | Out-Null
    $a = @('build', '--release', '--locked', '-p', 'larp', '--target', $Target) + $Jobs
    if ($env:PLAY_PS_TEST) { $a = @('xwin') + $a }
    $pure = $env:CARGO_FEATURE_PURE
    $env:CARGO_FEATURE_PURE = $null
    $env:CARGO_TARGET_DIR = $null
    # the compiler flags a fork's own build names (KEY.rustflags)
    $flags = $env:RUSTFLAGS
    if (Src "$key.rustflags") { $env:RUSTFLAGS = Src "$key.rustflags" }
    # KEY.lto and KEY.units: the link-time optimisation and the number of codegen units of the release build, where
    # sources.txt names them (Vodka's own release script: one unit)
    $lto = $env:CARGO_PROFILE_RELEASE_LTO; $units = $env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS
    if (Src "$key.lto") { $env:CARGO_PROFILE_RELEASE_LTO = Src "$key.lto" }
    if (Src "$key.units") { $env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS = Src "$key.units" }
    # KEY.pgo.url, KEY.pgo.sha256, KEY.pgo.commit: a profile of this program at that commit, measured in play
    # (profile-guided optimisation); used only for the commit it was measured on
    if ((Src "$key.pgo.url") -and (Src "$key.pgo.commit") -eq $commit) {
        $env:RUSTFLAGS = ("$($env:RUSTFLAGS) -C profile-use=" + (Get-Release "$key.pgo")).Trim()
    }
    Push-Location $dir
    try {
        Run 'cargo' $a
        if ($LASTEXITCODE) { Die "$key did not build (its replacement shaders need dxc.exe, which the Windows SDK of Visual Studio's Build Tools has)" }
    } finally { Pop-Location; $env:CARGO_FEATURE_PURE = $pure; $env:RUSTFLAGS = $flags; $env:CARGO_PROFILE_RELEASE_LTO = $lto; $env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS = $units }
    # the program's name: larp, or what a fork of larp calls it (KEY.bin)
    $prog = Src "$key.bin"
    if (-not $prog) { $prog = 'larp' }
    if (-not (Test-Path (P $tdir $Target 'release' "$prog.exe"))) { Die "${key}: the build made no $prog.exe" }
    if (-not @(Get-ChildItem (Join-Path $tdir 'shader-replace') -Filter '*.dxil' -ErrorAction SilentlyContinue).Count) { Die "${key}: the build compiled no replacement shaders" }
    $dir
}

# Streamline DIR: NVIDIA's Streamline for DLSS frame generation into DIR, each file checked
function Streamline($dir) {
    $sl = Get-Release 'streamline'
    New-Item -ItemType Directory -Force $dir | Out-Null
    foreach ($f in 'sl.interposer.dll', 'sl.common.dll', 'sl.dlss_g.dll', 'sl.reflex.dll', 'sl.pcl.dll', 'nvngx_dlssg.dll') {
        Unzip-Entry $sl ("^bin/x64/" + [regex]::Escape($f) + '$') (Join-Path $dir $f)
        if ((Sum (Join-Path $dir $f)) -ne (Src "streamline.$f.sha256")) { Die "$f is not the file sources.txt names (SHA-256)" }
    }
    foreach ($f in 'license.txt', '3rd-party-licenses.md') { Unzip-Entry $sl ('^' + [regex]::Escape($f) + '$') (Join-Path $dir $f) }
}
# Vodka (layers\cnf-vodka092, its last release, and layers\cnf-vodka, 0.9.0): only when named. A fork of larp for Windows and NVIDIA cards (github.com/skuza-oss/vodka,
# GPL-3.0-or-later; that address is offline, Vodka Continued's repository has its source), built from its source at the
# commit sources.txt names, the way its own scripts\build-release.ps1 builds its program: larp's recipe, the program
# named vodka.exe. Nothing in its source is changed. Its launcher window and its installer are not built, and what
# its launcher offers to download is not fetched, except what a LarpCity package carries beside the program and SDL3.
foreach ($v in 'vodka092', 'vodka') {
    if ($Only -cnotcontains "cnf-$v") { continue }
    $name = "Vodka $(Src "$v.version")"
    Say "$name (from its source: the Windows program and its shaders)"
    $dir = Larp $v
    $new = P $Out 'layers' "cnf-$v.new"
    if (Test-Path $new) { Remove-Item -Recurse -Force $new }
    $bin = Join-Path $new 'bin'
    New-Item -ItemType Directory -Force (Join-Path $bin 'dlss'), (Join-Path $bin 'D3D12') | Out-Null
    # its replacement shaders, where the program takes them by itself
    Copy-Item -Recurse (P $dir 'target' 'shader-replace') (Join-Path $bin 'shader-replace')
    Get-ChildItem (Join-Path $bin 'shader-replace') -Recurse -Filter '*.part' | Remove-Item -Force
    $sl = Get-Release 'streamline'
    foreach ($f in 'nvngx_dlss.dll', 'nvngx_dlssd.dll', 'nvngx_dlssg.dll') { Unzip-Entry $sl ("bin/x64/" + [regex]::Escape($f) + '$') (P $bin 'dlss' $f) }
    Fsr (Join-Path $bin 'fsr')
    $d3d12 = Get-Release 'd3d12'
    foreach ($f in 'D3D12Core.dll', 'd3d12SDKLayers.dll') { Unzip-Entry $d3d12 ("^build/native/bin/x64/" + [regex]::Escape($f) + '$') (P $bin 'D3D12' $f) }
    # SDL3.dll, for PlayStation controllers: the release Vodka's own scripts\get-runtimes.ps1 names
    Unzip-Entry (Get-Release 'sdl3') '^SDL3\.dll$' (Join-Path $bin 'SDL3.dll')
    if ((Sum (Join-Path $bin 'SDL3.dll')) -ne (Src 'sdl3.dll.sha256')) { Die "cnf-${v}: SDL3.dll is not the file sources.txt names (SHA-256)" }
    # NVIDIA's Streamline, which Vodka's DLSS frame generation goes through
    Streamline (Join-Path $bin 'streamline')
    Record $new $name $v @(
        "$name (github.com/skuza-oss/vodka), a fork of larp for Windows and NVIDIA cards, built as its own scripts\build-release.ps1 builds its program: cargo build --release -p larp, fat link-time optimisation, one codegen unit.",
        "bin\shader-replace: its replacement shaders, compiled from the same source by dxc.",
        "bin\dlss and bin\streamline are NVIDIA's (its Streamline kit; DLSS frame generation goes through bin\streamline), bin\fsr AMD's, bin\D3D12 Microsoft's Direct3D 12 runtime, bin\SDL3.dll libsdl.org's: see sources.txt.",
        "Not in here: Vodka's launcher, and what that launcher downloads besides (MFG-Unlocker, XeSS)."
    )
    # the program PlayVice looks for goes in last
    Copy-Item (P $dir 'target' $Target 'release' 'vodka.exe') (Join-Path $bin 'vodka.exe')
    Swap $new (P $Out 'layers' "cnf-$v")
}

# ---------------------------------------------------------------- what makers publish
# Tag-Of KEY: the release this run takes: the one the environment names (PLAY_VODKAC_TAG), else the one in sources.txt
function Tag-Of($key) {
    $given = [Environment]::GetEnvironmentVariable('PLAY_' + ($key -replace '^cnf-', '').ToUpperInvariant() + '_TAG')
    if (-not $given) { return (Src "$key.tag") }
    if ($given -notmatch '^[0-9A-Za-z.-]{1,60}$') { Die "${key}: not a release's name: $given" }
    $given
}
# Fork-Name KEY NAME: what a release the environment names is called, checked; else NAME and the version in sources.txt
function Fork-Name($key, $name) {
    $given = [Environment]::GetEnvironmentVariable('PLAY_' + ($key -replace '^cnf-', '').ToUpperInvariant() + '_NAME')
    if ($given -match ('^' + [regex]::Escape($name) + ' [0-9A-Za-z. ]{1,30}$')) { return $given }
    "$name $(Src "$key.version")"
}
# Released KEY VARIANT: the file a fork's makers published for a release, in PLAY_WORK\dl; gives its path. VARIANT: whose
# package of it (KEY.VARIANT.asset), or nothing. The release sources.txt names is checked against the SHA-256 there. One
# that came after is checked against the checksum its makers' page has for it (SHA256SUMS.txt, or GitHub's own): that
# shows a broken download, and trusts that page for the rest.
function Released($key, $variant) {
    $of = $key
    if ($variant) { $of = "$key.$variant" }
    $base = Src "$key.release"; $tag = Tag-Of $key; $name = Src "$of.asset"; $sum = Src "$of.sha256"
    $dl = P $Work 'dl' "$key-$tag"
    New-Item -ItemType Directory -Force $dl | Out-Null
    if ($tag -cne (Src "$key.tag")) {
        $hit = @(Sums $base $tag $dl | ForEach-Object { if ($_ -match ('^([0-9a-f]{64}) +\*?(' + (Src "$of.match") + ')\s*$')) { , @($Matches[1], $Matches[2]) } }) | Select-Object -First 1
        if (-not $hit) { Die "${key}: no checksum this script knows at $base/$tag" }
        $sum = $hit[0]; $name = $hit[1]
    }
    $file = Join-Path $dl $name
    if ((Test-Path $file) -and (Sum $file) -eq $sum) { return $file }
    Write-Host "  downloading $base/$tag/$name"
    Invoke-WebRequest -UseBasicParsing -Uri "$base/$tag/$name" -OutFile "$file.part"
    if ((Sum "$file.part") -ne $sum) { Remove-Item "$file.part"; Die "${key}: $name is not the file its SHA-256 names" }
    Move-Item -Force "$file.part" $file
    $file
}
# Sums BASE TAG DIR: the checksums of a release's files, "SHA256  NAME" a line
function Sums($base, $tag, $dir) {
    $list = Join-Path $dir 'SHA256SUMS.txt'
    try {
        Invoke-WebRequest -UseBasicParsing -Uri "$base/$tag/SHA256SUMS.txt" -OutFile $list
        return [IO.File]::ReadAllLines($list)
    } catch { }
    # GitHub counts one for each file itself
    if ($base -notmatch '^https://github\.com/(.+)/releases/download$') { return }
    try { $r = Invoke-RestMethod -UseBasicParsing -Uri "https://api.github.com/repos/$($Matches[1])/releases/tags/$tag" } catch { return }
    foreach ($a in $r.assets) { "$($a.digest -replace '^sha256:', '')  $($a.name)" }
}
# Take-Leila PROGRAM DIR: the engine inside Leila's one program, into DIR, by PlayVice itself: the one that started this
# script, else the package's
function Take-Leila($program, $dir) {
    $exe = @($env:PLAY_EXE, (Join-Path $Out 'PlayVice.exe')) | Where-Object { $_ -and (Test-Path $_) } | Select-Object -First 1
    if (-not $exe) { Die "no PlayVice.exe in ${Out}: build the part launcher first" }
    # (a program with a window of its own: waited for by name)
    $p = Start-Process -FilePath $exe -ArgumentList '--unpack-leila', "`"$program`"", "`"$dir`"" -Wait -PassThru
    if ($p.ExitCode) { Die "could not take the engine out of ${program}: this Leila is packed another way than PlayVice knows" }
}
# Vc-Runtime: Microsoft's Visual C++ runtime, which these programs need and a new Windows does not have. When it is
# missing, Microsoft's own installer is fetched, its signature checked, and started: Windows asks for permission.
function Vc-Runtime {
    if (-not $OnWindows) { return }
    $sys = Join-Path $env:SystemRoot 'System32'
    $lacks = { @('vcruntime140.dll', 'vcruntime140_1.dll', 'msvcp140.dll' | Where-Object { -not (Test-Path (Join-Path $sys $_)) }).Count }
    if (-not (& $lacks)) { return }
    Say "Microsoft's Visual C++ runtime: when Windows asks, or a shield flashes in the taskbar, click it and choose Yes"
    $url = 'https://aka.ms/vs/17/release/vc_redist.x64.exe'
    $exe = P $Work 'dl' 'vc_redist.x64.exe'
    Invoke-WebRequest -UseBasicParsing -Uri $url -OutFile $exe
    $sig = Get-AuthenticodeSignature $exe
    if ($sig.Status -ne 'Valid' -or $sig.SignerCertificate.Subject -notmatch 'O=Microsoft Corporation') { Remove-Item $exe; Die "$url is not signed by Microsoft" }
    try { Start-Process -FilePath $exe -ArgumentList '/install', '/passive', '/norestart' -Wait } catch { }
    if (& $lacks) { Die "Microsoft's Visual C++ runtime is missing. Install it from $url, then press Play again." }
}
# Ready-Layer KEY NAME EXE LINES VARIANT: a fork's own published program as layers\KEY, unpacked into bin (from the folder
# KEY.inside of its package). Nothing is compiled and nothing in it is changed.
function Ready-Layer($key, $name, $exe, [string[]]$lines, $variant) {
    Say "$name (its makers' own program, checked)"
    # (larp's packages have what they use, Microsoft's runtime too)
    $larp = $key -eq 'cnf-larpcity'
    if (-not $larp) { Vc-Runtime }
    $pack = Released $key $variant
    $new = P $Out 'layers' "$key.new"
    if (Test-Path $new) { Remove-Item -Recurse -Force $new }
    $bin = Join-Path $new 'bin'
    New-Item -ItemType Directory -Force $bin | Out-Null
    if ($pack -like '*.zip') { [IO.Compression.ZipFile]::ExtractToDirectory($pack, $bin) } else { Take-Leila $pack $bin }
    $in = Src "$key.inside"
    if ($in -and (Test-Path (Join-Path $bin $in))) {
        $whole = Join-Path $new 'package'
        Move-Item $bin $whole
        Move-Item (Join-Path $whole $in) $bin
        $top = Split-Path -Parent (Join-Path $whole $in)
        foreach ($f in 'LICENSE.txt', 'THIRD-PARTY.txt', 'BUILD.txt') { if (Test-Path (Join-Path $top $f)) { Copy-Item (Join-Path $top $f) (Join-Path $new "MAKERS-$f") } }
        Remove-Item -Recurse -Force $whole
    }
    if (-not (Test-Path (Join-Path $bin $exe))) { Die "${key}: no $exe in $pack" }
    # what the makers' launcher fetches beside the program, where the package has none of its own
    if (-not (Test-Path (P $bin 'dlss' 'nvngx_dlss.dll'))) {
        $sl = Get-Release 'streamline'
        New-Item -ItemType Directory -Force (Join-Path $bin 'dlss') | Out-Null
        foreach ($f in 'nvngx_dlss.dll', 'nvngx_dlssd.dll', 'nvngx_dlssg.dll') { Unzip-Entry $sl ("bin/x64/" + [regex]::Escape($f) + '$') (P $bin 'dlss' $f) }
    }
    if (-not $larp -and -not (Test-Path (P $bin 'streamline' 'sl.interposer.dll'))) { Streamline (Join-Path $bin 'streamline') }
    if (-not (Test-Path (P $bin 'fsr' 'amd_fidelityfx_loader_dx12.dll')) -and -not (Test-Path (Join-Path $bin 'amd'))) { Fsr (Join-Path $bin 'fsr') }
    if (-not (Test-Path (P $bin 'D3D12' 'D3D12Core.dll'))) {
        New-Item -ItemType Directory -Force (Join-Path $bin 'D3D12') | Out-Null
        Unzip-Entry (Get-Release 'd3d12') '^build/native/bin/x64/D3D12Core\.dll$' (P $bin 'D3D12' 'D3D12Core.dll')
    }
    # SDL3.dll, for PlayStation controllers: the release Vodka's own scripts\get-runtimes.ps1 names
    if (-not $larp -and -not (Test-Path (Join-Path $bin 'SDL3.dll'))) {
        Unzip-Entry (Get-Release 'sdl3') '^SDL3\.dll$' (Join-Path $bin 'SDL3.dll')
        if ((Sum (Join-Path $bin 'SDL3.dll')) -ne (Src 'sdl3.dll.sha256')) { Die "${key}: SDL3.dll is not the file sources.txt names (SHA-256)" }
    }
    Record $new $name $key $lines
    Swap $new (P $Out 'layers' $key)
}
# Vodka Continued (layers\cnf-vodkac): only when named. Vodka, a fork of larp, kept going by others after its maker
# stopped (GPL-3.0-or-later): the program its makers publish, of the release sources.txt names or the one in
# PLAY_VODKAC_TAG (a release that came after).
if ($Only -ccontains 'cnf-vodkac') {
    $name = Fork-Name 'cnf-vodkac' 'Vodka Continued'
    Ready-Layer 'cnf-vodkac' $name 'vodka-continued.exe' @(
        "$name (git.gtahub.st/ClemEsBot1/vodka-continued), Vodka kept going: the program its makers published, unchanged.",
        "Release $(Tag-Of 'cnf-vodkac'). It needs a processor with AVX2. Its source is at the address and commit above.",
        "bin\dlss and bin\streamline are NVIDIA's (its Streamline kit), bin\fsr AMD's, bin\D3D12 Microsoft's Direct3D 12 runtime, bin\SDL3.dll libsdl.org's: see sources.txt.",
        "PlayVice starts vodka-continued.exe itself (its renderer Legacy), not its launcher and not its native renderer."
    )
}
# Suspect Classic (layers\cnf-suspect): only when named. The engine of VIctory Suspect (GPL-3.0-or-later), a fork of
# larp by way of larp-more-better: the package its makers publish, with NVIDIA's, AMD's and Microsoft's files in it.
if ($Only -ccontains 'cnf-suspect') {
    $name = Fork-Name 'cnf-suspect' 'VIctory Suspect'
    Ready-Layer 'cnf-suspect' $name 'suspect-classic.exe' @(
        "$name (github.com/DKSus17/Suspect): the engine Suspect Classic its makers published, unchanged.",
        "Release $(Tag-Of 'cnf-suspect'). It needs a processor with AVX2. Its source is the folder engine at the address above.",
        "Not in here: its launcher, and its second engine, Suspect Native."
    )
}
# LarpCity (layers\cnf-larpcity): only when named. larp itself (GPL-3.0-or-later): its makers' package for this PC's card.
if ($Only -ccontains 'cnf-larpcity') {
    $name = Fork-Name 'cnf-larpcity' 'LarpCity'
    $card = Card
    Ready-Layer 'cnf-larpcity' $name 'larp.exe' @(
        "$name (git.larpcity.xyz/larpcity/larp): the program its makers published for $card cards, unchanged.",
        "Release $(Tag-Of 'cnf-larpcity'). It needs a processor with AVX2. Its source is at the address and commit above.",
        "Everything in bin is from that package. Not in here: its launcher and its scripts."
    ) $card
}
# Leila (layers\leila): only when named. Her engine, larp renamed with Leila's patches (GPL-3.0-or-later), out of the one
# program her maker publishes.
if ($Only -ccontains 'leila') {
    $name = Fork-Name 'leila' 'Leila'
    Ready-Layer 'leila' $name 'leila.exe' @(
        "$name (github.com/tshadofr/Leila): the engine inside the program her maker published, unchanged.",
        "Release $(Tag-Of 'leila'). Its source is at the address and commit above.",
        "bin\amd (AMD's FidelityFX), bin\D3D12 (Microsoft's) and bin\SDL3.dll come out of that program too. bin\dlss and",
        "bin\streamline are NVIDIA's (its Streamline kit): see sources.txt. Not in here: Leila's own launcher window."
    )
}
# WingVIn (layers\wingvin and data\wingvin): only when named. PengVIn for Windows, by makers of its own, for AMD cards.
# It keeps its settings, saves and shaders beside its program, so the program goes into data\wingvin\app, where an
# uninstall leaves the saves. What is there of the player's stays. It updates itself from then on.
if ($Only -ccontains 'wingvin') {
    $name = "WingVIn $(Src 'wingvin.version')"
    Say "$name (its makers' own program, checked)"
    Vc-Runtime
    $zip = Released 'wingvin'
    $tmp = P $Out 'data' 'wingvin' 'new'
    if (Test-Path $tmp) { Remove-Item -Recurse -Force $tmp }
    New-Item -ItemType Directory -Force $tmp | Out-Null
    [IO.Compression.ZipFile]::ExtractToDirectory($zip, $tmp)
    if (-not (Test-Path (P $tmp 'WingVIn' 'WingVIn.exe'))) { Die "wingvin: no WingVIn.exe in $zip" }
    $app = P $Out 'data' 'wingvin' 'app'
    New-Item -ItemType Directory -Force $app | Out-Null
    try { Copy-Item -Path (P $tmp 'WingVIn' '*') -Destination $app -Recurse -Force }
    catch { Die "could not put WingVIn into ${app}: close it, then press Play again ($($_.Exception.Message))" }
    Remove-Item -Recurse -Force $tmp
    $new = P $Out 'layers' 'wingvin.new'
    if (Test-Path $new) { Remove-Item -Recurse -Force $new }
    New-Item -ItemType Directory -Force $new | Out-Null
    Record $new $name 'wingvin' @(
        "$name (git.gtahub.st/wingvindev/WingVIn), PengVIn for Windows: the program its makers published, unchanged.",
        "It is in data\wingvin\app, with its settings, saves and shaders beside it, and updates itself.",
        "For AMD cards: RX 6000, 7000 and 9000, with Resizable BAR on."
    )
    Swap $new (P $Out 'layers' 'wingvin')
}

# ---------------------------------------------------------------- NVIDIA's files
if (Want 'nvidia') {
    Say 'NVIDIA Streamline and DLSS'
    $sl = Get-Release 'streamline'
    $nv = P $Out 'nvidia'
    if (Test-Path $nv) { Remove-Item -Recurse -Force $nv }
    New-Item -ItemType Directory -Force $nv | Out-Null
    foreach ($f in 'sl.interposer.dll', 'sl.common.dll', 'sl.dlss.dll', 'sl.dlss_g.dll', 'sl.reflex.dll', 'sl.pcl.dll', 'nvngx_dlss.dll', 'nvngx_dlssg.dll') {
        Unzip-Entry $sl ("bin/x64/" + [regex]::Escape($f) + '$') (Join-Path $nv $f)
    }
    $z = [IO.Compression.ZipFile]::OpenRead($sl)
    try {
        foreach ($e in $z.Entries | Where-Object { $_.FullName -match '(^|/)license\.txt$|bin/x64/.*license.*\.txt$' }) {
            [IO.Compression.ZipFileExtensions]::ExtractToFile($e, (Join-Path $lic ('NVIDIA-' + $e.Name)), $true)
        }
    } finally { $z.Dispose() }
}

# ---------------------------------------------------------------- PlayVice
if (Want 'launcher') {
    Say 'PlayVice'
    Toolchain $Here | Out-Null
    $env:CARGO_TARGET_DIR = P $Work 'target' 'play'
    Push-Location $Here
    try {
        Run 'cargo' (@('build', '--release', '--locked') + $Jobs)
        if ($LASTEXITCODE) { Die 'PlayVice did not build' }
    } finally { Pop-Location }
    try { Copy-Item (P $env:CARGO_TARGET_DIR 'release' 'playvice.exe') (Join-Path $Out 'PlayVice.exe') -Force }
    catch { Die "could not put the new PlayVice.exe into ${Out}: close PlayVice, then run this again" }
}
Copy-Item (Join-Path $Here 'PACKAGE-README.txt') (Join-Path $Out 'README.txt') -Force
Copy-Item (Join-Path $Repo 'LICENSE') (Join-Path $lic 'GPL-3.0.txt') -Force
foreach ($f in 'michroma', 'coveredbyyourgrace', 'barlow') { Copy-Item (P $Here 'assets' "OFL-$f.txt") (Join-Path $lic "Font-$f-OFL.txt") -Force }
# the way back to this repository: PlayVice builds a fork that is not in the package yet with its scripts
Write-Text (Join-Path $Out 'source.txt') "$Repo`n"

# SOURCES.txt: what is in the package now and where it comes from
function Has($f) { Test-Path (P $Out 'layers' $f) }
$head = ''
if (Have git) { $head = @(Read-Out 'git' @('-C', $Repo, 'rev-parse', 'HEAD')) | Select-Object -First 1 }
if (-not $head) { $head = 'unknown' }
$t = @(
    "Where each program in this package comes from (written by build-all.ps1 on $(Get-Date -Format yyyy-MM-dd)).",
    'The forks and PlayVice are GPL-3.0-or-later (licences\GPL-3.0.txt): whoever has a program may ask for its source.',
    '',
    "PlayVice             launcher\ of the PlayVice repository, commit $head"
)
# LarpCity, and a fork of your own: from the record their build left
foreach ($b in @(Get-ChildItem (P $Out 'layers') -Directory | ForEach-Object { Join-Path $_.FullName 'BUILD.txt' } | Where-Object { Test-Path $_ })) {
    $r = @{}
    foreach ($l in [IO.File]::ReadAllLines($b)) { if ($l -match '^([a-z ]+): *(.*)$') { $r[$Matches[1]] = $Matches[2] } }
    if ($r['address']) { $t += ('{0,-20} {1}  {2}' -f $r['fork'], $r['address'], $r['commit']) }
}
$t += @(
    '',
    'Not built here:',
    "nvidia\                    NVIDIA's Streamline and DLSS: $(Src 'streamline.url') (licences\NVIDIA-*)",
    "layers\*\bin\fsr         AMD's FidelityFX DLLs: $(Src 'fsr.base') (licences\AMD-FidelityFX.txt)",
    "layers\*\bin\dlss        NVIDIA's DLSS, from the same Streamline kit",
    "layers\*\bin\D3D12       Microsoft's Direct3D 12 runtime: $(Src 'd3d12.url')",
    'fonts inside PlayVice      Michroma, Covered By Your Grace and Barlow (licences\Font-*-OFL.txt)',
    '',
    'Made on Windows: it has no Linux PlayVice program and no LarpCity for Linux. Use',
    'build-all.sh on Linux for those.',
    ''
)
Write-Text (Join-Path $Out 'SOURCES.txt') ($t -join "`r`n")

Say 'Done'
if (-not $Only.Count) { Write-Host "Start it with: $Out\PlayVice.exe. Pick your game folder the first time." }
