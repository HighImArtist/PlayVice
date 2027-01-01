# PlayVice

[![Latest release](https://img.shields.io/github/v/release/HighImArtist/PlayVice?label=release)](https://github.com/HighImArtist/PlayVice/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/HighImArtist/PlayVice/total)](https://github.com/HighImArtist/PlayVice/releases)
[![Licence](https://img.shields.io/github/license/HighImArtist/PlayVice)](LICENSE)
![Windows and Linux](https://img.shields.io/badge/runs%20on-Windows%20%7C%20Linux-blue)

**[Download for Windows](https://github.com/HighImArtist/PlayVice/releases/latest/download/PlayVice.exe)** · **[Download for Linux](https://github.com/HighImArtist/PlayVice/releases/latest/download/PlayVice-linux)** · [Ask a question](https://github.com/HighImArtist/PlayVice/discussions) · [Report a bug](https://github.com/HighImArtist/PlayVice/issues/new/choose)

**One launcher for Vodka Continued, Vodka, VIctory Suspect, [LarpCity](https://git.larpcity.xyz/larpcity/larp),
[Leila](https://github.com/tshadofr/Leila) and WingVIn, on Windows and Linux.** Pick a tape, press Play. PlayVice gets
the layer (its makers' own release, or built from its source on your PC), keeps every version apart, follows new
releases and updates itself.

<p align="center"><img src="docs/hero.webp" alt="PlayVice" width="100%"></p>

<table>
  <tr>
    <td width="50%" align="center"><a href="docs/library.webp"><img src="docs/library.webp" alt="Library: every version on its own card"></a><br><sub>Library: every version on its own card</sub></td>
    <td width="50%" align="center"><a href="docs/mods.webp"><img src="docs/mods.webp" alt="Mods: one place for every build"></a><br><sub>Mods: one place for every build</sub></td>
  </tr>
</table>

> **Bring your own files.** PlayVice is a launcher and nothing else. This repository and the programs built from
> it contain no game, no game files and nothing taken from one: you point PlayVice at a copy you own. It is not
> affiliated with or endorsed by any game developer, publisher or console maker.

## Download

| System | What to do |
|---|---|
| **Windows 10 / 11** | Download `PlayVice.exe` from the [latest release](https://github.com/HighImArtist/PlayVice/releases/latest) and start it. That one file is enough. |
| **Linux** | Download `PlayVice-linux` from the [latest release](https://github.com/HighImArtist/PlayVice/releases/latest), `chmod +x` it and run it. You also need Steam with Proton Experimental. |

It works with NVIDIA and AMD cards. PlayVice finds your system, your card and Proton by itself.

| Build | NVIDIA | AMD | Windows | Linux | On the first Play |
|---|---|---|---|---|---|
| Vodka Continued 1.1.5 | yes | yes | yes | with Proton | downloads (a few hundred MB) |
| VIctory Suspect 3.3.1 (its Suspect Classic engine) | yes | no | yes | with Proton | downloads |
| WingVIn 0.1.22, the Windows port of PengVIn | no | RX 6000, 7000, 9000 | yes | no | downloads |
| PengVIn 0.3.3 | no | RX 6000, 7000, 9000 | no | yes | builds |
| Vodka 0.9.2, the last one of its own makers | RTX | no | yes | with Proton | builds (an hour or more) |
| Vodka 0.9.0 | RTX | no | yes | with Proton | builds (an hour or more) |
| LarpCity 1.4.3 | yes | yes, and Intel Arc | yes | with Proton | downloads |
| Leila 2.5.1 | yes | yes | yes | with Proton | downloads |

## First start

1. Start PlayVice and pick the folder of your own copy.
2. Pick a tape under the deck. Vodka Continued is the one to begin with. S is for cards with 6 to 12 GB, X for 16 GB
   and more.
3. Press Play. The first time, PlayVice gets the build: it downloads the makers' release, or it downloads the source
   and builds it on your PC, which takes a while. That happens once. After that, Play starts it right away.

Only the two Vodkas (and a fork of your own) are built on your PC. On Windows that needs Git, Rust and Visual Studio's C++ Build Tools. When one is
missing, Play says which and installs them for you with winget after your yes (Settings, Game, BUILD TOOLS shows them
too). On Linux `install.sh` checks the tools.

## What you get

- **You can see where it comes from.** LarpCity, Leila, Vodka Continued, VIctory Suspect and WingVIn are the files
  their makers publish, unchanged, and PlayVice only uses them when their SHA-256 is the one in
  [`launcher/sources.txt`](launcher/sources.txt). Vodka 0.9.2, Vodka 0.9.0 and PengVIn are compiled on your PC from the exact
  commit that list names. A later
  release comes only after your yes, and is checked against the checksum its makers' page has for it. The files nobody
  can build (NVIDIA's DLSS, AMD's FSR, Microsoft's runtime) come from their makers, with a pinned SHA-256 too.
- **New releases, your choice.** Every start looks for new releases of LarpCity, Leila, Vodka Continued and VIctory
  Suspect. For a new stable release, Play asks first, tells you what can go wrong, and you pick
  UPDATE, NOT NOW or SKIP THIS RELEASE.
- **Versions side by side.** Each card has its own saves, settings and caches (on Linux its own Proton prefix).
  A version that breaks something cannot break another, and going back is one click.
- **What you already have keeps working (Windows).** PlayVice looks for a LarpCity or Leila that is on the PC
  already and puts it in the Library as it stands: it starts with its pipelines, saves and settings, so nothing
  is compiled twice.
- **An update is one Play.** A new build starts with your newest save and with the pipelines of the build you
  played before it. When another build has a newer save than the one you chose, Play tells you and you pick.
- **Settings as a page.** Graphics and quality settings, upscaler, frame generation, frame cap and Reflex are in
  the window, and they are written to the layer's own settings file. One button puts a build on the settings its
  own makers start it with, and one puts yours back.
- **Mods in one place.** Add a mod's zip once and every build has it, with a switch for each mod and for each build.
  An update of a build leaves them alone. ViceHook and VISE work too.
- **Out of the way while you play.** The window closes when the game starts and comes back when it ends.
- **Real frame rates.** PlayVice shows the layer's own frame count while you play and for the last session.
- **Any drive.** PlayVice's folder, and everything a build downloads, can live on the drive you choose.
- **Saves you can carry.** Export and import saves, or copy them from one card to another. What a card had is
  kept in a backup folder first.
- **Copies of your saves outside its folder.** PlayVice copies them at every start and after every game when they
  changed, to `Documents\PlayVice saves` on Windows and `~/.local/share/playvice-saves` on Linux. Lose PlayVice's
  folder and a new PlayVice takes your furthest save from there.
- **Buttons for what used to be typed.** Setting NVIDIA's shader heap on Windows, clearing a card's compiled shaders,
  and COPY LOG, which puts your version, PC and newest log in one text without your name.
- **It updates itself.** A start, and every half hour that the window is open, looks at the branch `playvice-updates`
  of this repository, checks the new program's SHA-256 and swaps it in. It runs from the next start.
- **A sandbox on Linux.** With bubblewrap installed, what you start runs without network and without your home
  folder. PengVIn is the exception: its own setup needs the network, so it runs outside it. Windows has no such box.
- **Your own fork.** Paste the address of a fork of the layer in the Library and it gets a card.

## What has been tried, and what has not

Honest status, 1 January 2027:

- **Linux**: works. Vodka 0.9.0 and earlier versions of LarpCity and Leila were played for many hours through PlayVice
  under Proton, on one PC with an NVIDIA card.
- **Windows**: `PlayVice.exe` is used by a few players on Windows PCs (their reports, not tests done here), and in a
  Windows 11 virtual machine it opened, downloaded Vodka Continued and started it.
- **New in 1.5.4 and 1.5.5, and hardly tried**: LarpCity 1.4.3 and Leila 2.5.1 as downloads (they downloaded and started in
  that virtual machine), and Vodka 0.9.0 and 0.9.2 for everybody (built on Linux, not on a real Windows PC yet). Nobody
  has played these through PlayVice on Windows yet.
- WingVIn and PengVIn need an AMD card, which was not there to test with.
- New in 1.3.1 and not tried on a real Windows PC yet: installing the build tools from the window and the NVIDIA
  button. The installer was run under Wine with stand-ins for winget and Visual Studio.
- The question about a new stable release has not come up by itself yet: no release newer than the cards exists.

[`launcher/README.md`](launcher/README.md) has the full description: the window, every card, every setting, the
build scripts and the command line.

## Build it yourself

```sh
git clone https://github.com/HighImArtist/PlayVice.git
PlayVice/install.sh          # Linux: checks the tools, builds PlayVice, adds it to the menu
```

On Windows: double-click `install.cmd`. PlayVice alone is `cargo build --release` in `launcher/` (Rust, with
[egui](https://github.com/emilk/egui)).

## What is in this repository

| Path | What |
|---|---|
| `launcher/` | PlayVice: the program (`src/`), its build scripts for Linux and Windows, `sources.txt` |
| `install.sh`, `install.cmd` | install PlayVice on this PC |
| `xtask/` | `cargo xtask policy`, the check that keeps everything but our own text out |

The repository holds text that was written for it, five open font files (SIL Open Font License) and pictures of
its own window. `cargo xtask policy` refuses anything else by its name, its first bytes and long runs of encoded
data: no executables, archives, textures, audio or data tables can be committed.

## Contributing

Issues and pull requests are welcome: a bug with its log (`COPY LOG` in the window), a card that does not build, a
Windows PC where a step fails. Run `cargo xtask install-hooks` once, so the policy check runs on every commit.

## Credits

- [LarpCity](https://git.larpcity.xyz/larpcity/larp) and [Leila](https://github.com/tshadofr/Leila) by tshadofr are
  layers PlayVice gets and starts. They are their makers' work; what the window offers follows Leila's own launcher.
- Vodka, Vodka Continued, VIctory Suspect, PengVIn and WingVIn are their makers' work too. `launcher/sources.txt` has the
  address each one comes from. WingVIn has its own window and updates itself; PlayVice only fetches and starts it.
- PlayVice began inside a fork of [VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA).
- [egui](https://github.com/emilk/egui) draws the window. Michroma, Covered By Your Grace and Barlow are the fonts.
- [Proton](https://github.com/ValveSoftware/Proton) by Valve, [Wine](https://www.winehq.org/),
  [vkd3d-proton](https://github.com/HansKristian-Work/vkd3d-proton), [bubblewrap](https://github.com/containers/bubblewrap)
  and [cargo-xwin](https://github.com/rust-cross/cargo-xwin) are what the Linux side stands on.
- NVIDIA's DLSS and AMD's FSR files are theirs; they are downloaded from them at build time and are not in this
  repository.

## Licence

GPL-3.0-or-later. See [LICENSE](LICENSE).
