# build-fork.ps1: gets a fork's source and builds its program on this PC, by itself (Windows; build-fork.sh is the
# same for Linux). PlayVice runs it the first time you press Play on a fork that is not built yet; it also works by hand.
#
#   build-fork.cmd                      the forks it knows and which of them are built ("list" does the same)
#   build-fork.cmd longroad             builds that fork
#   build-fork.cmd https://github.com/someone/their-fork      your own fork: remembered, then built
#   build-fork.cmd tools                only checks the tools (install.cmd does this)
#
#   -Install FOLDER     also put the program into that PlayVice folder (FOLDER\layers\<fork>\), ready to start
#   -Newest             the fork's newest source instead of the version forks.txt names (own forks: always the newest)
#   -At COMMIT|TAG      that version
#   -Fetch              only download (the source and its Rust packages); nothing is compiled
#   -Rebuild            compile again even when that version is built already
#   -Package NAME       the program to build, when the fork has several
#   -Features LIST      Cargo features for it
#   -NoAsk              never ask anything: when a tool is missing it stops and says so (PlayVice starts it this way)
#   JOBS=6              (environment) parallel compile jobs; default: all threads but two. The build runs at the
#                       lowest priority.
#
# Where things go (FORKS_DIR, default %LOCALAPPDATA%\play-build\forks):
#   <fork>\src          the source as downloaded: never changed
#   <fork>\bin          the built program and BUILD.txt (what it was built from and how PlayVice starts it)
#   <fork>\build.log    the last build's output
#   own-forks.txt       the forks you added yourself (OWN_LIST names another file; PlayVice uses data\own-forks.txt)
# The forks it knows are in forks.txt beside this script, one line per fork.
#
# A build runs code the fork's author wrote (build scripts), as the fork itself does when you play it. On Linux both
# run in a closed box; Windows has none, so here they run as you. Git never sends a login to a fork's address.
#
# Needs Git, Rust (rustup) and Visual Studio's C++ Build Tools: install.cmd gets them.
param(
    [Parameter(Position = 0)][string]$What,
    [string]$Install,
    [string]$At,
    [string]$Package,
    [string]$Features,
    [switch]$Newest,
    [switch]$Fetch,
    [switch]$Rebuild,
    [switch]$NoAsk
)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$Here = $PSScriptRoot
function Die($t) { Write-Host "build-fork: $t" -ForegroundColor Red; exit 1 }
. (Join-Path $Here 'win-tools.ps1')
# PLAY_PS_TEST: this script's own steps tried on Linux (PowerShell 7 with cargo-xwin); not a way to build there
if (-not $OnWindows -and -not $env:PLAY_PS_TEST) { Die 'this is the Windows script. On Linux: build-fork.sh' }

$Work = if ($env:PLAY_WORK) { $env:PLAY_WORK } else { Join-Path $env:LOCALAPPDATA 'play-build' }
$Root = if ($env:FORKS_DIR) { $env:FORKS_DIR } else { Join-Path $Work 'forks' }
$List = Join-Path $Here 'forks.txt'
$Own = if ($env:OWN_LIST) { $env:OWN_LIST } else { Join-Path $Root 'own-forks.txt' }
$Jobs = if ($env:JOBS -match '^[0-9]+$') { $env:JOBS } else { [Math]::Max(1, [Environment]::ProcessorCount - 2) }
if ($Install) { $Install = [IO.Path]::GetFullPath($Install) }
# names PlayVice has for the forks it always has, and this script's own words
$Reserved = 'list', 'tools', 'cnf-s', 'cnf-x', 'cnf-rc-s', 'cnf-rc-x', 'cnf-130-s', 'cnf-130-x'

function Valid-Id($id) { $id -cmatch '^[a-z0-9][a-z0-9-]{0,39}$' }
function Slug($s) { ($s.ToLowerInvariant() -replace '[^a-z0-9]', '-').Trim('-') }
function Bare($a) { $a = $a.Trim().TrimEnd('/'); if ($a.EndsWith('.git')) { $a = $a.Substring(0, $a.Length - 4) }; $a }

# ---------------------------------------------------------------- the list
function Entries {   # every fork of forks.txt and of the own list
    foreach ($f in $List, $Own) {
        if (-not (Test-Path $f)) { continue }
        foreach ($line in [IO.File]::ReadAllLines($f)) {
            if ($line.TrimStart().StartsWith('#')) { continue }
            $p = @($line.Split([char[]]'|', 7) | ForEach-Object { $_.Trim() })
            if ($p.Count -lt 4 -or -not (Valid-Id $p[0]) -or -not $p[3]) { continue }
            while ($p.Count -lt 7) { $p += '' }
            New-Object psobject -Property @{ Id = $p[0]; Name = $p[1]; Card = $p[2]; Address = $p[3]; Commit = $p[4]; Program = $p[5]; Note = $p[6] }
        }
    }
}
function Lookup($id) { Entries | Where-Object { $_.Id -ceq $id } | Select-Object -First 1 }
function Record($file, $key) {   # a field of a BUILD.txt
    foreach ($l in [IO.File]::ReadAllLines($file)) { if ($l.StartsWith("${key}:")) { return $l.Substring($key.Length + 1).Trim() } }
    ''
}
function State($id) {
    $b = P $Root $id 'bin' 'BUILD.txt'
    if (Test-Path $b) { $c = Record $b 'commit'; return "built $(Record $b 'built') from $($c.Substring(0, [Math]::Min(10, $c.Length)))" }
    if (Test-Path (P $Root $id 'src' '.git')) { return 'downloaded, not built' }
    'not built'
}
function Show {
    Write-Host 'Forks build-fork can build:'
    foreach ($e in Entries) {
        $card = if ($e.Card) { $e.Card } else { 'any' }
        Write-Host ('  {0,-16} {1,-22} {2,-10} {3}' -f $e.Id, $e.Name, $card, (State $e.Id))
        if ($e.Note) { Write-Host "      $($e.Note)" }
    }
    Write-Host "`nbuild-fork.cmd <name> builds one; build-fork.cmd https://... adds a fork of your own."
}

# git for a fork's address: https only, no login asked for or sent, no hooks, none of this PC's own git settings (the
# file Git's installer wrote stays in use: it holds where Git finds its certificates)
function Git-Args {
    @('-c', "core.hooksPath=$NoHooks", '-c', 'credential.helper=', '-c', 'advice.detachedHead=false', '-c', 'core.autocrlf=false',
        '-c', 'core.longpaths=true', '-c', 'core.fsmonitor=false', '-c', 'protocol.allow=never', '-c', 'protocol.https.allow=always')
}
function Fork-Git([string[]]$A) { Run 'git' ((Git-Args) + $A) }
function Fork-Git-Out([string[]]$A) { Read-Out 'git' ((Git-Args) + $A) }
function Git-Setup {
    New-Item -ItemType Directory -Force $Root, (Join-Path $Root '.no-hooks') | Out-Null
    $script:NoHooks = (Join-Path $Root '.no-hooks') -replace '\\', '/'
    $none = Join-Path $Root '.no-gitconfig'
    if (-not (Test-Path $none)) { Write-Text $none '' }
    $env:GIT_CONFIG_GLOBAL = $none
    $env:GIT_TERMINAL_PROMPT = '0'
    $env:GCM_INTERACTIVE = 'never'
}

function Taken($id) {
    if (-not (Valid-Id $id) -or ($Reserved -ccontains $id) -or (Lookup $id)) { return $true }
    (Test-Path (P $Root $id)) -and -not (Test-Path (P $Root $id '.build-fork'))
}
function Add-Own($given) {   # an address -> its id, remembered in the own-forks list
    $addr = Bare $given
    $known = Entries | Where-Object { (Bare $_.Address) -eq $addr } | Select-Object -First 1
    if ($known) { return $known.Id }
    Git-Setup
    Fork-Git-Out @('ls-remote', '--exit-code', $given, 'HEAD') | Out-Null
    if ($LASTEXITCODE) { Die "cannot read $given (is the address right, and is it public?)" }
    $parts = $addr.Split('/')
    $repo = $parts[$parts.Count - 1]
    $id = Slug $repo
    # a name already in use (the list, a word of this script, a folder it did not make) gets the owner in front
    if (Taken $id) { $id = (Slug $parts[$parts.Count - 2]) + '-' + $id }
    if (Taken $id) { Die "the name $id is taken: add the fork by hand to $Own (id | name | card | address | commit | program | note)" }
    New-Item -ItemType Directory -Force (Split-Path -Parent $Own) | Out-Null
    $text = if (Test-Path $Own) { [IO.File]::ReadAllText($Own) } else { "# Forks added by hand, as   id | name | card | address | commit | program | note   (see forks.txt)`n" }
    if (-not $text.EndsWith("`n")) { $text += "`n" }
    Write-Text $Own ($text + "$id | $repo | any | $given | | | own fork, added $(Get-Date -Format yyyy-MM-dd)`n")
    $id
}

# ---------------------------------------------------------------- one fork
# which program the workspace builds: the one named, else the only one in apps\, else a known name
function Pick-Program($meta, $want) {
    $sep = [IO.Path]::DirectorySeparatorChar
    $apps = $meta.workspace_root.TrimEnd('\', '/') + $sep + 'apps' + $sep
    $bins = @(foreach ($p in $meta.packages) {
            foreach ($t in $p.targets) {
                if (@($t.kind) -contains 'bin') { New-Object psobject -Property @{ Package = $p.name; Bin = $t.name; Folder = (Split-Path -Parent $p.manifest_path) } }
            }
        })
    $script:Programs = (@($bins | ForEach-Object { $_.Bin } | Sort-Object -Unique) -join ',')
    if ($want) { return @($bins | Where-Object { $_.Package -ceq $want -or $_.Bin -ceq $want }) | Select-Object -First 1 }
    $inApps = @($bins | Where-Object { ($_.Folder + $sep).StartsWith($apps, [StringComparison]::OrdinalIgnoreCase) })
    foreach ($pass in 0, 1) {
        $group = @(if ($pass -eq 0) { $inApps } else { $bins })
        if ($group.Count -eq 1) { return $group[0] }
        foreach ($known in 'victory', 'darner', 'larp', 'xcl') {
            $hit = @($group | Where-Object { $_.Bin -ceq $known })
            if ($hit.Count) { return $hit[0] }
        }
    }
    $null
}
# how the program is started: its own "play" when it has one (it sets everything itself), else "run <game> --execute";
# and the first word of its settings (VICTORY_..., DARNER_...): the one its source names most
function Start-And-Prefix($src, $folder) {
    $start = 'run'
    $own = @(Get-ChildItem -Recurse -File (Join-Path $folder 'src') -ErrorAction SilentlyContinue)
    # a command named Play: looked for where the program's commands are listed (enum Command); a fork's launcher window
    # can have a button of that name without the program having the command
    $cmds = @($own | Where-Object { Select-String -Path $_.FullName -Pattern '^\s*(pub(\([a-z]+\))?\s+)?enum Command\b' -CaseSensitive -Quiet -ErrorAction SilentlyContinue })
    $where = if ($cmds.Count) { $cmds } else { $own }
    if ($where.Count -and (Select-String -Path $where.FullName -Pattern '^\s*Play(\s*[{(,]|$)' -CaseSensitive -Quiet -ErrorAction SilentlyContinue)) { $start = 'play' }
    $files = @($own) + @('crates', 'apps' | ForEach-Object { Join-Path $src $_ } | Where-Object { Test-Path $_ } | ForEach-Object { Get-ChildItem -Recurse -File $_ })
    $paths = @($files | ForEach-Object { $_.FullName })
    $words = @()
    if ($paths.Count) { $words = @(Select-String -Path $paths -Pattern '"[A-Z][A-Z0-9]*_(STREAMLINE|DATA)_DIR"' -CaseSensitive -AllMatches -ErrorAction SilentlyContinue | ForEach-Object { $_.Matches } | ForEach-Object { $_.Value }) }
    $top = $words | Group-Object -CaseSensitive | Sort-Object @{ Expression = 'Count'; Descending = $true }, @{ Expression = 'Name'; Descending = $true } | Select-Object -First 1
    $prefix = if ($top -and $top.Name -cmatch '^"([A-Z0-9]+)_[A-Z]+_DIR"$') { $Matches[1] } else { 'VICTORY' }
    @{ Start = $start; Prefix = $prefix }
}
function Install-Into($id, $dir) {   # the fork's bin folder into the PlayVice folder
    if (-not (Test-Path $Install -PathType Container)) { Die "-Install ${Install}: no such folder" }
    $out = P $Install 'layers' $id
    New-Item -ItemType Directory -Force $out | Out-Null
    Copy-Item (P $dir 'bin' '*.exe') $out -Force
    Copy-Item (P $dir 'bin' 'SHA256SUMS') $out -Force
    Copy-Item (P $dir 'bin' 'BUILD.txt') (Join-Path $out 'BUILD.txt') -Force   # last: PlayVice takes the fork as installed when this file is there
    Write-Host "installed: $out"
}
function Build($id) {
    $e = Lookup $id
    if (-not $e) { Die "no fork named $id (build-fork.cmd list shows them)" }
    $name = if ($e.Name) { $e.Name } else { $id }
    $addr = $e.Address
    if ($addr -cnotmatch '^https://[A-Za-z0-9._~/:@+-]+$') { Die "${name}: its address is not a plain https address: $addr" }
    $dir = P $Root $id
    $src = P $dir 'src'
    $bin = P $dir 'bin'
    if ((Test-Path $dir) -and -not (Test-Path (P $dir '.build-fork'))) { Die "$dir was not made by build-fork: not touched" }
    $want = if ($At) { $At } elseif ($Newest -or -not $e.Commit) { 'origin/HEAD' } else { $e.Commit }
    # built before at this very version: nothing to compile
    $record = Join-Path $bin 'BUILD.txt'
    if (-not $Rebuild -and -not $Fetch -and $want -ne 'origin/HEAD' -and (Test-Path $record) -and
        (Record $record 'commit').StartsWith($want) -and (Test-Path (Join-Path $bin '*.exe'))) {
        Write-Host "${name}: version $($want.Substring(0, [Math]::Min(10, $want.Length))) is built already ($bin)"
        if ($Install) { Install-Into $id $dir }
        return
    }
    Need-Tools (-not $NoAsk)
    Git-Setup

    Say "${name}: source ($addr)"
    New-Item -ItemType Directory -Force $dir | Out-Null
    Write-Text (P $dir '.build-fork') "$addr`n"
    if (-not (Test-Path (P $src '.git'))) {
        Fork-Git @('clone', '--quiet', '--no-hardlinks', $addr, $src)
        if ($LASTEXITCODE) { Die "could not download $addr" }
    } else {
        if (@(Fork-Git-Out @('-C', $src, 'status', '--porcelain', '--untracked-files=no')).Count) { Die "$src has changes; it is meant to stay as downloaded" }
        Fork-Git @('-C', $src, 'remote', 'set-url', 'origin', $addr)
        Fork-Git @('-C', $src, 'fetch', '--quiet', '--tags', '--prune', 'origin')
        if ($LASTEXITCODE) { Die "could not reach $addr" }
        Fork-Git @('-C', $src, 'remote', 'set-head', 'origin', '--auto')
    }
    Fork-Git @('-C', $src, 'checkout', '--quiet', '--detach', $want)
    if ($LASTEXITCODE) { Die "no version '$want' in $addr" }
    if (Test-Path (P $src '.gitmodules')) {
        Fork-Git @('-C', $src, 'submodule', 'update', '--quiet', '--init', '--recursive')
        if ($LASTEXITCODE) { Die "could not download what $addr builds on (its submodules)" }
    }
    Fork-Git @('-C', $src, 'log', '-1', '--format=%h  %cs  %s')
    if (-not (Test-Path (P $src 'Cargo.toml'))) { Die "no Cargo.toml in ${addr}: not a Rust project this script can build" }

    Say "${name}: Rust toolchain"
    $ch = Toolchain $src
    Write-Host "Rust $ch"

    $env:CARGO_TARGET_DIR = P $dir 'target'
    $env:CARGO_FEATURE_PURE = '1'   # blake3 in Rust instead of assembly (the same program either way)
    Push-Location $src
    try {
        Say "${name}: Rust packages"
        $locked = @(); if (Test-Path (P $src 'Cargo.lock')) { $locked = @('--locked') }
        Run 'cargo' (@('fetch') + $locked)
        if ($LASTEXITCODE) { Die "could not download the fork's Rust packages" }
        $json = @(Read-Out 'cargo' @('metadata', '--no-deps', '--offline', '--format-version', '1')) -join "`n"
        if (-not $json) { Die "could not read the fork's workspace (cargo metadata)" }
        $asked = if ($Package) { $Package } else { $e.Program }
        $pick = Pick-Program ($json | ConvertFrom-Json) $asked
        if (-not $pick) { Die "which program? This fork has: $Programs. Say it with -Package NAME" }
        Write-Host "program: $($pick.Bin).exe (package $($pick.Package))"
        if ($Fetch) { Write-Host "`ndownloaded: $src   (build-fork.cmd $id builds it)"; return }

        Say "${name}: build ($Jobs jobs, lowest priority; a first build takes five to fifteen minutes)"
        $feat = @(); if ($Features) { $feat = @('--features', $Features) }
        $a = @('build', '--offline') + $locked + @('--release', '--target', $Target, '-p', $pick.Package, '--bin', $pick.Bin) + $feat + @('-j', "$Jobs")
        if ($env:PLAY_PS_TEST) { $a = @('xwin') + $a }
        Run-Log 'cargo' $a (P $dir 'build.log')
        if ($LASTEXITCODE) { Die "the build failed: see $(P $dir 'build.log')" }
        $compiler = @(Read-Out 'rustc' @('--version')) | Select-Object -First 1
    } finally { Pop-Location }
    $exe = P $env:CARGO_TARGET_DIR $Target 'release' "$($pick.Bin).exe"
    if (-not (Test-Path $exe)) { Die "the build ended without $exe (see $(P $dir 'build.log'))" }

    $kind = Start-And-Prefix $src $pick.Folder
    $start = $kind.Start
    $prefix = $kind.Prefix

    New-Item -ItemType Directory -Force $bin | Out-Null
    Remove-Item (Join-Path $bin '*.exe') -Force -ErrorAction SilentlyContinue
    Copy-Item $exe $bin -Force
    $commit = @(Fork-Git-Out @('-C', $src, 'log', '-1', '--format=%H')) | Select-Object -First 1
    $date = @(Fork-Git-Out @('-C', $src, 'log', '-1', '--format=%cs')) | Select-Object -First 1
    $card = if ($e.Card) { $e.Card } else { 'any' }
    $pkg = if ($Features) { "$($pick.Package) (features $Features)" } else { $pick.Package }
    Write-Text $record (@(
            "fork: $name", "id: $id", "card: $card", "address: $addr", "commit: $commit", "commit date: $date",
            "built: $(Get-Date -Format 'yyyy-MM-dd HH:mm')", "exe: $($pick.Bin).exe", "start: $start", "prefix: $prefix",
            "package: $pkg", "compiler: $compiler",
            'Built by build-fork.ps1 on Windows from the source as downloaded; nothing in it was changed.', ''
        ) -join "`n")
    Write-Text (Join-Path $bin 'SHA256SUMS') "$(Sum (Join-Path $bin "$($pick.Bin).exe"))  $($pick.Bin).exe`n"
    Say "${name}: done"
    $how = if ($start -eq 'play') { 'play <game>' } else { 'run <game> --execute' }
    Write-Host "built:   $(Join-Path $bin "$($pick.Bin).exe"), started with: $($pick.Bin).exe $how"
    if ($Install) { Install-Into $id $dir } else { Write-Host 'Not installed into PlayVice (-Install FOLDER does that; pressing Play there does it too).' }
}

# compile at the lowest priority: the PC stays usable (what this script starts takes the same)
try { (Get-Process -Id $PID).PriorityClass = 'Idle' } catch { }
if ($What -ceq '' -or $What -ceq 'list') { Show }
elseif ($What -ceq 'tools') { Need-Tools (-not $NoAsk); Write-Host 'build-fork: the tools are there.' }
elseif (Lookup $What) { Build $What }
elseif ($What -cmatch '^https://[A-Za-z0-9._~/:@+-]+$') { Build (Add-Own $What) }
else { Die "'$What' is not a fork in the list and not an https address. build-fork.cmd list shows the forks." }
