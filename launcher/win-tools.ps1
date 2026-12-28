# win-tools.ps1: what build-all.ps1 and build-fork.ps1 share on Windows: running a program, the tool check, the Rust
# a source asks for. Not started by itself; the script that reads it has its own Die.
#
# Windows PowerShell 5.1 runs these scripts (every Windows has it): nothing of PowerShell 7 in them.

$OnWindows = $env:OS -eq 'Windows_NT'
$Target = 'x86_64-pc-windows-msvc'

function Say($t) { Write-Host "`n== $t" -ForegroundColor Magenta }

# P a b c: the path a\b\c
function P {
    $p = [string]$args[0]
    for ($i = 1; $i -lt $args.Count; $i++) { $p = Join-Path $p ([string]$args[$i]) }
    $p
}

function Have($c) { [bool](Get-Command $c -ErrorAction SilentlyContinue) }

# Run PROGRAM ARGS: the program's text, both kinds, to the screen (or to the log PlayVice keeps); its exit code is in
# $LASTEXITCODE and nothing is given back. cargo and git write their progress as error text, and Windows PowerShell
# stops a script that is set to stop on errors when it meets such text: so it is read here with "Continue" set.
function Run([string]$Exe, [string[]]$A) {
    $ErrorActionPreference = 'Continue'
    & $Exe @A 2>&1 | ForEach-Object { "$_" } | Out-Host
}

# Run-Log PROGRAM ARGS FILE: the same, with a copy in FILE
function Run-Log([string]$Exe, [string[]]$A, [string]$Log) {
    $ErrorActionPreference = 'Continue'
    & $Exe @A 2>&1 | ForEach-Object { "$_" } | Tee-Object -FilePath $Log | Out-Host
}

# Read-Out PROGRAM ARGS: the lines the program printed; its error text is dropped
function Read-Out([string]$Exe, [string[]]$A) {
    $ErrorActionPreference = 'Continue'
    $all = & $Exe @A 2>&1
    @($all | Where-Object { $_ -isnot [System.Management.Automation.ErrorRecord] } | ForEach-Object { "$_" })
}

# text files without the mark Windows PowerShell puts in front of UTF-8 (PlayVice reads them)
function Write-Text([string]$File, [string]$Text) { [IO.File]::WriteAllText($File, $Text, (New-Object System.Text.UTF8Encoding $false)) }

function Sum($file) { (Get-FileHash -Algorithm SHA256 $file).Hash.ToLowerInvariant() }

# what installers added to PATH since this window (or PlayVice) was started
function Refresh-Path {
    if (-not $OnWindows) { return }
    $env:Path = (@([Environment]::GetEnvironmentVariable('Path', 'Machine'), [Environment]::GetEnvironmentVariable('Path', 'User'), (P $env:USERPROFILE '.cargo' 'bin'), $env:Path) | Where-Object { $_ }) -join ';'
}

# the folder of a Visual Studio (or its Build Tools) that has the C++ compiler, or nothing
function Vc-Tools {
    if (-not $OnWindows) { return 'not Windows' }
    $vswhere = P ${env:ProgramFiles(x86)} 'Microsoft Visual Studio' 'Installer' 'vswhere.exe'
    if (-not (Test-Path $vswhere)) { return $null }
    @(Read-Out $vswhere @('-products', '*', '-requires', 'Microsoft.VisualStudio.Component.VC.Tools.x86.x64', '-property', 'installationPath')) | Select-Object -First 1
}

function Offer([bool]$Ask, $what, $id, $extra) {
    if (-not $Ask) { Die "$what is missing. Run install.cmd in the repository's folder once: it gets what the builds need." }
    if (-not (Have winget)) { Die "$what is missing. Install it, then run this again." }
    $a = Read-Host "$what is missing. Install it now with winget? (y/n)"
    if ($a -notmatch '^[yY]') { Die "$what is needed." }
    $w = @('install', '--id', $id, '-e', '--source', 'winget', '--accept-package-agreements', '--accept-source-agreements')
    if ($extra) { $w += @('--override', $extra) }
    & winget @w | Out-Host
    Refresh-Path
}

# Need-Tools ASK: Git, Rust (rustup) and Visual Studio's C++ Build Tools. With ASK it offers to install what is missing
# with winget; without (a build PlayVice started: there is nobody to answer) it stops and names install.cmd.
function Need-Tools([bool]$Ask) {
    Refresh-Path
    if (-not (Have git)) { Offer $Ask 'Git' 'Git.Git' $null }
    if (-not (Have rustup)) { Offer $Ask 'Rust (rustup)' 'Rustlang.Rustup' $null }
    if (-not (Vc-Tools)) {
        Offer $Ask "Visual Studio's C++ Build Tools" 'Microsoft.VisualStudio.2022.BuildTools' '--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended'
    }
    foreach ($c in 'git', 'rustup', 'cargo') { if (-not (Have $c)) { Die "$c is still not found: open a new window and run this again." } }
    if (-not (Vc-Tools)) { Die "Visual Studio's C++ Build Tools are still not found: finish their install (a restart can be needed), then run this again." }
}

# Python 3 under the name Leila's own build script calls it by (python). Windows has a stand-in of that name that
# only points at the Store: it prints no version.
function Have-Python {
    if (-not (Have python)) { return $false }
    $v = @(Read-Out 'python' @('--version')) | Select-Object -First 1
    "$v" -match '^Python 3\.'
}

# Need-Python ASK: Python 3 as `python`. One that is installed under Python's own starter (py) only is put on this
# window's PATH; with ASK a missing one is offered through winget (for this user, with python on PATH).
function Need-Python([bool]$Ask) {
    Refresh-Path
    if ((-not (Have-Python)) -and (Have py)) {
        $exe = @(Read-Out 'py' @('-3', '-c', 'import sys; print(sys.executable)')) | Select-Object -First 1
        if ($exe -and (Test-Path "$exe")) { $env:Path = (Split-Path -Parent "$exe") + ';' + $env:Path }
    }
    if (-not (Have-Python)) { Offer $Ask 'Python 3' 'Python.Python.3.13' '/passive InstallAllUsers=0 PrependPath=1 Include_test=0' }
    if (-not (Have-Python)) { Die 'Python 3 is still not found: open a new window and run this again.' }
}

# Toolchain DIR: the Rust the source in DIR asks for (rust-toolchain.toml or rust-toolchain; stable without), installed
# when it is missing. Only that file is read here; no code of the source runs. Gives the toolchain's name.
function Toolchain($dir) {
    $ch = 'stable'
    foreach ($f in 'rust-toolchain.toml', 'rust-toolchain') {   # rustup takes the second when both are there
        $tt = Join-Path $dir $f
        if (-not (Test-Path $tt)) { continue }
        $lines = @([IO.File]::ReadAllLines($tt))
        if ($lines -match '^\s*path\s*=') { Die "the source names a compiler folder of its own ($f, path): not built" }
        $named = @($lines | ForEach-Object { if ($_ -match '^\s*channel\s*=\s*"([^"]+)"') { $Matches[1] } })
        # the old form of the file: the name alone on a line
        if (-not $named.Count) { $named = @($lines | ForEach-Object { $_.Trim() } | Where-Object { $_ -match '^[A-Za-z0-9][A-Za-z0-9._-]*$' }) }
        if ($named.Count) { $ch = $named[0] }
    }
    $have = @(Read-Out 'rustup' @('toolchain', 'list'))
    if (-not ($have -match ('^' + [regex]::Escape($ch) + '(-|\s|$)'))) {
        Run 'rustup' @('toolchain', 'install', $ch, '--profile', 'minimal', '--no-self-update')
        if ($LASTEXITCODE) { Die "rustup could not install Rust $ch" }
    }
    Run 'rustup' @('target', 'add', '--toolchain', $ch, $Target)
    if ($LASTEXITCODE) { Die "rustup could not add $Target to Rust $ch" }
    $ch
}
