# build-all.ps1: builds PlayVice and LarpCity into one package folder, on Windows. You bring only your own copy of the
# game (the folder with game_scarlett_master.exe); PlayVice asks for it on its first start.
#
#   build-all.cmd [package folder]                      everything; default folder: PlayVice\ beside this repository
#   build-all.cmd -Only NAME[,NAME] [package folder]    only these parts, the rest is left as it is
#       NAME: launcher (PlayVice itself), nvidia, and the cards, only when named, never in a full build:
#             cnf-vodkac (Vodka Continued), cnf-suspect (Suspect Classic) and wingvin (WingVIn, for AMD cards), which
#             are their makers' own programs, downloaded and checked: no Git, Rust or compiler is needed for them;
#             cnf-131 (larp v1.3.1 release candidate 4) and leila, which are built from their source
#   -NoAsk     never ask anything: when a tool is missing it stops and says so (PlayVice starts it this way)
#   JOBS=6     (environment) parallel compile jobs; without it the compiler takes every thread. PlayVice passes the
#              number of its THIS PC box.
#   PLAY_CARD  (environment) amd or nvidia: which of LarpCity's builds to make; without it the card is looked up.
#              PlayVice passes the card it found.
#   (or: powershell -ExecutionPolicy Bypass -File build-all.ps1 ...)
#
# install.cmd in the repository's folder runs "-Only launcher,nvidia" of this into %USERPROFILE%\Games\PlayVice and
# adds the shortcuts: PlayVice itself, no card. A card that is not in the package is built the first time you press
# Play on it: PlayVice runs "-Only <part>" of this script for LarpCity's cards, and build-fork.ps1 for a fork of your
# own.
#
# - LarpCity is compiled from its source at the exact commit in sources.txt (the build for this PC's card, AMD or
#   NVIDIA, with its replacement shaders). Nothing in its source is changed.
# - What cannot be built comes from its maker, each file checked against the SHA-256 in sources.txt: NVIDIA's Streamline
#   and DLSS, AMD's FidelityFX and Microsoft's Direct3D 12 runtime.
# A full first run downloads about 1 GB and compiles PlayVice and LarpCity: count on half an hour or more. Later runs
# reuse what they can (sources, downloads and build output in PLAY_WORK, default %LOCALAPPDATA%\play-build; about 20 GB).
# A package folder that already exists keeps its data\ (saves, caches, settings); its programs are replaced.
#
# Needs Git, Rust (rustup) and Visual Studio's C++ Build Tools, and for the part leila Python 3; it offers to install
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
$Parts = 'launcher', 'nvidia', 'cnf-131', 'larp-release', 'leila', 'cnf-vodkac', 'cnf-suspect', 'wingvin'
# the parts that only download and check what makers publish
$Ready = 'nvidia', 'cnf-vodkac', 'cnf-suspect', 'wingvin'
# "-Only a,b" arrives as one word when the script is started with -File
$Only = @($Only | ForEach-Object { "$_" -split ',' } | ForEach-Object { $_.Trim() } | Where-Object { $_ })
foreach ($o in $Only) { if ($Parts -cnotcontains $o) { Die "no part named $o (there are: $($Parts -join ', '))" } }
# Want NAME: is this part asked for (all of them without -Only)
function Want($n) { (-not $Only.Count) -or ($Only -ccontains $n) }
# cnf-131 (larp v1.3.1 release candidate 4, built from its source): only when named, never in a full build
$V131 = $Only -ccontains 'cnf-131'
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
# the part larp-release: its source is larp's repository at the commit the environment names (see below)
$Sources['larp-release.git'] = 'https://git.larpcity.xyz/larpcity/larp https://github.com/larpcity/larp'
$Sources['larp-release.commit'] = "$($env:PLAY_LARP_COMMIT)"
$Sources['larp-release.package'] = 'larp'
# the part leila: a release of Leila that came after sources.txt, when the environment names its commit
if ($env:PLAY_LEILA_COMMIT) { $Sources['leila-repo.commit'] = "$($env:PLAY_LEILA_COMMIT)" }
# the parts cnf-vodkac and cnf-suspect: a release that came after sources.txt, when the environment names it (its
# commit, for the build record)
foreach ($k in 'vodkac', 'suspect') {
    $c = [Environment]::GetEnvironmentVariable("PLAY_$($k.ToUpperInvariant())_COMMIT")
    if ($c -match '^[0-9a-f]{40}$') { $Sources["cnf-$k.commit"] = $c }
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
# ---------------------------------------------------------------- LarpCity, from its source
# (its old folder is replaced only after its build: a build that fails leaves what was there)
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

# Card: amd or nvidia, the build of LarpCity for this PC's card (nvidia's is also the one for any other card)
function Card {
    if ($env:PLAY_CARD -eq 'amd' -or $env:PLAY_CARD -eq 'nvidia') { return $env:PLAY_CARD }
    $names = ''
    try { $names = (@(Get-CimInstance Win32_VideoController | ForEach-Object { "$($_.Name)" }) -join ' | ') } catch { }
    if ($names -match 'NVIDIA|GeForce') { return 'nvidia' }
    if ($names -match 'AMD|Radeon') { return 'amd' }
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

# Cnf-Layer KEY FOLDER NAME CARD: larp from the source of KEY (sources.txt) as layers\FOLDER, the build for CARD
# cards, with what its own package carries beside the program
function Cnf-Layer($key, $folder, $name, $card) {
    Say "$name (from its source: the Windows build for $card cards, and its shaders)"
    $dir = Larp $key
    $new = P $Out 'layers' "$folder.new"
    if (Test-Path $new) { Remove-Item -Recurse -Force $new }
    $bin = Join-Path $new 'bin'
    New-Item -ItemType Directory -Force (Join-Path $bin 'dlss'), (Join-Path $bin 'D3D12') | Out-Null
    # each of LarpCity's builds has its own set of replacement shaders: PlayVice names this folder to the program
    Copy-Item -Recurse (P $dir 'target' 'shader-replace') (Join-Path $bin "shader-replace-$card")
    Get-ChildItem (Join-Path $bin "shader-replace-$card") -Recurse -Filter '*.part' | Remove-Item -Force
    # NVIDIA's DLSS from its Streamline kit, AMD's FidelityFX from AMD, Microsoft's Direct3D 12 runtime from its
    # package: the files LarpCity's own package carries
    $sl = Get-Release 'streamline'
    foreach ($f in 'nvngx_dlss.dll', 'nvngx_dlssd.dll', 'nvngx_dlssg.dll') { Unzip-Entry $sl ("bin/x64/" + [regex]::Escape($f) + '$') (P $bin 'dlss' $f) }
    Fsr (Join-Path $bin 'fsr')
    $d3d12 = Get-Release 'd3d12'
    foreach ($f in 'D3D12Core.dll', 'd3d12SDKLayers.dll') { Unzip-Entry $d3d12 ("^build/native/bin/x64/" + [regex]::Escape($f) + '$') (P $bin 'D3D12' $f) }
    Copy-Item (P $dir 'docs' 'controls.example.ini') $new
    Record $new "$name ($card)" $key @(
        "$name, the Windows build for $card cards, built as larp says: cargo build --release -p larp.",
        "bin\shader-replace-${card}: larp's replacement shaders, compiled from the same source by dxc.",
        "bin\dlss is NVIDIA's (its Streamline kit), bin\fsr AMD's, bin\D3D12 Microsoft's Direct3D 12 runtime: see sources.txt."
    )
    # the program PlayVice looks for goes in last
    $exe = 'larp.exe'
    if ($card -eq 'amd') { $exe = 'larp-amd.exe' }
    Copy-Item (P $dir 'target' $Target 'release' 'larp.exe') (Join-Path $bin $exe)
    Swap $new (P $Out 'layers' $folder)
}
# larp v1.3.1 release candidate 4 (layers\cnf-131): only when named
if ($V131) { $card = Card; Cnf-Layer "cnf-131-$card" 'cnf-131' 'LarpCity v1.3.1 RC4' $card }
# A release of larp that came after this script was written (the part larp-release, only when named; PlayVice finds
# such releases and starts this): larp at the commit PLAY_LARP_COMMIT (the one of this PC's card), as
# layers\PLAY_LARP_FOLDER, built the way v1.3.1 RC4 is. A release that needs another recipe stops here.
if ($Only -ccontains 'larp-release') {
    if ("$($env:PLAY_LARP_COMMIT)" -notmatch '^[0-9a-f]{40}$') { Die 'larp-release: PLAY_LARP_COMMIT has to name a commit (40 hex digits)' }
    if ("$($env:PLAY_LARP_FOLDER)" -notmatch '^cnf-[a-z0-9-]{1,40}$') { Die 'larp-release: PLAY_LARP_FOLDER has to name the card''s folder (cnf-...)' }
    $name = 'LarpCity (a newer release)'
    if ($env:PLAY_LARP_NAME) { $name = "$($env:PLAY_LARP_NAME)" }
    $card = Card
    Cnf-Layer 'larp-release' "$($env:PLAY_LARP_FOLDER)" $name $card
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
# Released KEY: the file a fork's makers published for a release, in PLAY_WORK\dl; gives its path. The release
# sources.txt names is checked against the SHA-256 there. One that came after is checked against the list of checksums
# its makers publish with it (SHA256SUMS.txt): that shows a broken download, and trusts the makers' own page for the rest.
function Released($key) {
    $base = Src "$key.release"; $tag = Tag-Of $key; $name = Src "$key.asset"; $sum = Src "$key.sha256"
    $dl = P $Work 'dl' "$key-$tag"
    New-Item -ItemType Directory -Force $dl | Out-Null
    if ($tag -cne (Src "$key.tag")) {
        $list = Join-Path $dl 'SHA256SUMS.txt'
        Invoke-WebRequest -UseBasicParsing -Uri "$base/$tag/SHA256SUMS.txt" -OutFile $list
        $hit = @([IO.File]::ReadAllLines($list) | ForEach-Object { if ($_ -match ('^([0-9a-f]{64}) +\*?(' + (Src "$key.match") + ')\s*$')) { , @($Matches[1], $Matches[2]) } }) | Select-Object -First 1
        if (-not $hit) { Die "${key}: $tag has no file this script knows" }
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
# Vc-Runtime: Microsoft's Visual C++ runtime, which these programs need and a new Windows does not have. When it is
# missing, Microsoft's own installer is fetched, its signature checked, and started: Windows asks for permission.
function Vc-Runtime {
    if (-not $OnWindows) { return }
    $sys = Join-Path $env:SystemRoot 'System32'
    $lacks = { @('vcruntime140.dll', 'vcruntime140_1.dll', 'msvcp140.dll' | Where-Object { -not (Test-Path (Join-Path $sys $_)) }).Count }
    if (-not (& $lacks)) { return }
    Say "Microsoft's Visual C++ runtime"
    $url = 'https://aka.ms/vs/17/release/vc_redist.x64.exe'
    $exe = P $Work 'dl' 'vc_redist.x64.exe'
    Invoke-WebRequest -UseBasicParsing -Uri $url -OutFile $exe
    $sig = Get-AuthenticodeSignature $exe
    if ($sig.Status -ne 'Valid' -or $sig.SignerCertificate.Subject -notmatch 'O=Microsoft Corporation') { Remove-Item $exe; Die "$url is not signed by Microsoft" }
    try { Start-Process -FilePath $exe -ArgumentList '/install', '/passive', '/norestart' -Wait } catch { }
    if (& $lacks) { Die "Microsoft's Visual C++ runtime is missing. Install it from $url, then press Play again." }
}
# Ready-Layer KEY NAME EXE LINES: a fork's own published program as layers\KEY, unpacked into bin. Nothing is compiled
# and nothing in it is changed.
function Ready-Layer($key, $name, $exe, [string[]]$lines) {
    Say "$name (its makers' own program, checked)"
    Vc-Runtime
    $zip = Released $key
    $new = P $Out 'layers' "$key.new"
    if (Test-Path $new) { Remove-Item -Recurse -Force $new }
    $bin = Join-Path $new 'bin'
    New-Item -ItemType Directory -Force $bin | Out-Null
    [IO.Compression.ZipFile]::ExtractToDirectory($zip, $bin)
    if (-not (Test-Path (Join-Path $bin $exe))) { Die "${key}: no $exe in $zip" }
    # what the makers' launcher fetches beside the program, where the package has none of its own
    if (-not (Test-Path (P $bin 'dlss' 'nvngx_dlss.dll'))) {
        $sl = Get-Release 'streamline'
        New-Item -ItemType Directory -Force (Join-Path $bin 'dlss') | Out-Null
        foreach ($f in 'nvngx_dlss.dll', 'nvngx_dlssd.dll', 'nvngx_dlssg.dll') { Unzip-Entry $sl ("bin/x64/" + [regex]::Escape($f) + '$') (P $bin 'dlss' $f) }
    }
    if (-not (Test-Path (P $bin 'streamline' 'sl.interposer.dll'))) {
        $sl = Get-Release 'streamline'
        New-Item -ItemType Directory -Force (Join-Path $bin 'streamline') | Out-Null
        foreach ($f in 'sl.interposer.dll', 'sl.common.dll', 'sl.dlss_g.dll', 'sl.reflex.dll', 'sl.pcl.dll', 'nvngx_dlssg.dll') {
            Unzip-Entry $sl ("^bin/x64/" + [regex]::Escape($f) + '$') (P $bin 'streamline' $f)
            if ((Sum (P $bin 'streamline' $f)) -ne (Src "streamline.$f.sha256")) { Die "${key}: $f is not the file sources.txt names (SHA-256)" }
        }
        foreach ($f in 'license.txt', '3rd-party-licenses.md') { Unzip-Entry $sl ('^' + [regex]::Escape($f) + '$') (P $bin 'streamline' $f) }
    }
    if (-not (Test-Path (P $bin 'fsr' 'amd_fidelityfx_loader_dx12.dll'))) { Fsr (Join-Path $bin 'fsr') }
    if (-not (Test-Path (P $bin 'D3D12' 'D3D12Core.dll'))) {
        New-Item -ItemType Directory -Force (Join-Path $bin 'D3D12') | Out-Null
        Unzip-Entry (Get-Release 'd3d12') '^build/native/bin/x64/D3D12Core\.dll$' (P $bin 'D3D12' 'D3D12Core.dll')
    }
    # SDL3.dll, for PlayStation controllers: the release Vodka's own scripts\get-runtimes.ps1 names
    if (-not (Test-Path (Join-Path $bin 'SDL3.dll'))) {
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

# ---------------------------------------------------------------- Leila
# Leila's engine as layers\leila (the part leila, only when named; PlayVice starts it for Leila's cards): Leila's
# repository at the commit sources.txt names, or at PLAY_LEILA_COMMIT for a release that came later, built by
# Leila's own engine\build.ps1. That script takes larp at the commit Leila names, renames it (Python), applies
# Leila's patches, builds it and fetches SDL3.dll and AMD's FidelityFX files, each checked. What it makes is what
# Leila's own package carries as its engine: PlayVice starts it without Leila's launcher window.
$Leila = $Only -ccontains 'leila'
if ($Leila) {
    if ($env:PLAY_LEILA_COMMIT -and "$($env:PLAY_LEILA_COMMIT)" -notmatch '^[0-9a-f]{40}$') { Die 'leila: PLAY_LEILA_COMMIT has to name a commit (40 hex digits)' }
    $name = 'Leila 2.1.0'
    if ("$($env:PLAY_LEILA_NAME)" -match '^Leila [0-9A-Za-z. ]{1,30}$') { $name = "$($env:PLAY_LEILA_NAME)" }
    Say "$name (larp at Leila's base commit, renamed, with Leila's patches; built from that source by Leila's own script)"
    Need-Python (-not $NoAsk)
    $repo = Fetch 'leila-repo'
    $script = P $repo 'engine' 'build.ps1'
    if (-not (Test-Path $script)) { Die 'Leila: this release has no engine\build.ps1: it is made another way now' }
    $new = P $Out 'layers' 'leila.new'
    if (Test-Path $new) { Remove-Item -Recurse -Force $new }
    $bin = Join-Path $new 'bin'
    New-Item -ItemType Directory -Force $new | Out-Null
    # the script's own work folder, beside the sources (PlayVice's UNINSTALL takes the folders named leila-...)
    $lwork = P $Work 'src' 'leila-work'
    $pure = $env:CARGO_FEATURE_PURE
    $env:CARGO_FEATURE_PURE = $null
    if ($env:JOBS -match '^[0-9]+$') { $env:CARGO_BUILD_JOBS = "$($env:JOBS)" }
    try {
        # in a PowerShell of its own: the script stops at its first error, and what git and cargo write as error
        # text must not count as one
        $ps = (Get-Process -Id $PID).Path
        Run $ps @('-NoProfile', '-NonInteractive', '-ExecutionPolicy', 'Bypass', '-File', $script, '-Work', $lwork, '-Out', $bin)
        if ($LASTEXITCODE) { Die "Leila's engine\build.ps1 stopped (see above): $name is not built" }
    } finally { $env:CARGO_FEATURE_PURE = $pure; $env:CARGO_BUILD_JOBS = $null }
    if (-not (Test-Path (Join-Path $bin 'leila.exe'))) { Die 'Leila: the build made no leila.exe' }
    if (-not @(Get-ChildItem (Join-Path $bin 'shader-replace') -Filter '*.dxil' -ErrorAction SilentlyContinue).Count) { Die 'Leila: the build compiled no replacement shaders' }
    Copy-Item (P $repo 'LICENSE') (Join-Path $lic 'Leila-GPL-3.0.txt') -Force
    if (Test-Path (P $bin 'amd' 'LICENSE.md')) { Copy-Item (P $bin 'amd' 'LICENSE.md') (Join-Path $lic 'AMD-FidelityFX.txt') -Force }
    Record $new $name 'leila-repo' @(
        "${name}: its engine, built by Leila's own engine\build.ps1 from larp ($(Src 'leila-base.git')) at the commit Leila's",
        "engine\BASE names, renamed by Leila's engine\rename.py, with the patches of Leila's engine\patches.",
        "bin\shader-replace: the replacement shaders, compiled from the same source. bin\amd is AMD's FidelityFX,",
        "bin\SDL3.dll from libsdl.org's release, both fetched and checked by that script. Leila's own launcher window",
        "(launcher\ of its source) is not built: PlayVice starts the engine as it starts a LarpCity card."
    )
    Swap $new (P $Out 'layers' 'leila')
}

# ---------------------------------------------------------------- NVIDIA's files
# (also with Leila when they are not there yet: Leila's engine takes DLSS and Streamline from this folder)
if ((Want 'nvidia') -or ($Leila -and -not (Test-Path (P $Out 'nvidia' 'nvngx_dlss.dll')))) {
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
