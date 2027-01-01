# install.ps1: PlayVice on this PC in one go (Windows). Double-click install.cmd in the repository's folder.
#
#   install.cmd [folder]        default folder: %USERPROFILE%\Games\PlayVice
#
# What it does:
#   1. runs build-all.ps1 for PlayVice itself: checks the tools (Git, Rust, Visual Studio's C++ Build Tools) and offers
#      to install what is missing with winget, builds PlayVice, and fetches NVIDIA's DLSS files from NVIDIA. A few
#      minutes once the tools are there.
#   2. adds PlayVice to the Start menu and the desktop
# No fork is installed. Every fork is built from its source the first time you press Play on it: PlayVice gets the
# source and compiles it, once (five to fifteen minutes a fork), with the tools this installer checked.
# (Vodka Continued ahead of time: launcher\build-all.cmd -Only cnf-vodkac.)
# Nothing of the game is in this repository: you point PlayVice at your own copy on its first start.
# Running it again updates PlayVice; data\ (saves, caches, settings) and the forks already built are kept. A run that
# stopped carries on where it was: sources, downloads and build output are kept in %LOCALAPPDATA%\play-build.
param([Parameter(Position = 0)][string]$Out)
$ErrorActionPreference = 'Stop'
$Here = $PSScriptRoot
$Repo = Split-Path -Parent $Here
function Say($t) { Write-Host "`n== $t" -ForegroundColor Magenta }
function Die($t) { Write-Host "install: $t" -ForegroundColor Red; exit 1 }
if (-not $Out) { $Out = Join-Path $env:USERPROFILE 'Games\PlayVice' }
$Out = [IO.Path]::GetFullPath($Out)

# a source folder that came from a download has no history: it becomes a repository of its own, so that the build
# can name what PlayVice was built from
if (-not (Test-Path (Join-Path $Repo '.git')) -and (Get-Command git -ErrorAction SilentlyContinue)) {
    Push-Location $Repo
    try {
        & git init -q
        & git -c core.safecrlf=false add -A
        & git -c user.name=PlayVice -c user.email=playvice@localhost -c commit.gpgsign=false commit -q -m 'PlayVice source (from a download)'
    } finally { Pop-Location }
}

# the build in a PowerShell of its own: its end is then a plain exit code
# PlayVice and NVIDIA's files, no fork: each fork is built on its first Play
& powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $Here 'build-all.ps1') -Only 'launcher,nvidia' $Out
if ($LASTEXITCODE) { Die 'the build stopped (see above). Put right what it names and run install.cmd again: it carries on where it was.' }
$exe = Join-Path $Out 'PlayVice.exe'
if (-not (Test-Path $exe)) { Die "the build ended without $exe" }

Say 'Start menu and desktop'
$shell = New-Object -ComObject WScript.Shell
foreach ($dir in [Environment]::GetFolderPath('Programs'), [Environment]::GetFolderPath('Desktop')) {
    if (-not $dir -or -not (Test-Path $dir)) { continue }
    $link = $shell.CreateShortcut((Join-Path $dir 'PlayVice.lnk'))
    $link.TargetPath = $exe
    $link.WorkingDirectory = $Out
    $link.Description = 'One launcher for every fork: pick one, press Play'
    $link.Save()
    Write-Host "  $(Join-Path $dir 'PlayVice.lnk')"
}

Say 'PlayVice is installed'
Write-Host "Start it from the Start menu or the desktop, or: $exe"
Write-Host 'First start: pick the folder of your own copy of the game. Then pick a fork and press Play: a fork that is'
Write-Host 'not on this PC yet is built first, once.'
