# PlayVice

One window for LarpCity, the title's compatibility layer: its release v1.3.0 and, where its folder
is there, a release candidate. Press Play and the game starts with the chosen card. A card that is not on the PC
yet is built from larp's source first, by itself, and then started.

## The window

Three pages, switched in the rail at the left. What the window offers follows Leila, tshadofr's launcher for
Windows (github.com/tshadofr/Leila); its look and how it moves are PlayVice's own, and dressed for Christmas:
snow that steps aside for the pointer, a village at night with a glass bauble that is the Play button, a present as
the cover of each build that is not made yet, fairy lights round the chosen one, and a page's parts that come in one
after the other. Settings,
About has a switch that makes all of it stand still (`motion=0`); the window also stands still while another
window is the one in use, so it takes nothing from a running game.

The frame rate PlayVice shows is the layer's own count, read from its log (a line every five seconds): at the
bottom of the window while a game runs, and under Settings, This PC for the last session (the middle value, the
band it usually stayed in, the slowest frame in a hundred), menus and loading screens left out. "FPS counter"
(quick settings, and Settings, Game) shows the layer's own panel in the game from the start (`LARP_PERF_OVERLAY`;
F9 switches it there). "Check this PC" lists what a start needs with what was found.

- **Play**: the chosen card, what stands between it and the game (no game folder, not built yet, a missing
  Proton or Visual C++ runtime), the big button, and the quick settings: Series S or X, upscaler and its mode,
  frame generation, the frame cap, Reflex, first person.
- **Library**: every card with Play and Uninstall, the installs a player already had (Windows, see below), and the
  box for a fork of your own. Uninstall deletes the
  card's program in `layers/` and what its build left in the scripts' work folder (its source and build
  output), after asking once; the next Play builds it again from nothing. Saves, settings and caches (`data/`)
  stay. A release candidate that came as a download has no Uninstall: no script makes it again.
- **Settings**: Graphics and Quality are larp's own settings file (`data/<card>/data/7952987A/settings.ini`, the
  one its F10 menu writes) as a page. The file describes itself, so the page shows what the installed larp has.
  A pick writes that one line and leaves the rest of the file as it is; while a game runs the page is locked
  (larp writes the file itself then). Game has the game folder and PlayVice's own switches, Controls the button
  icons, This PC the cores and threads, Saves the export and import, About the version and the update address.

**PlayVice.exe by itself is enough.** Started without its folders beside it, it keeps everything in a folder of
the user's own (`%LOCALAPPDATA%\PlayVice`, on Linux `~/.local/share/PlayVice`; `PLAY_ROOT` names another) and
writes the build scripts it carries to `scripts/` there, again whenever the program has newer ones. On Windows
without Git, Rust or Visual Studio's C++ Build Tools, the first Play asks to install them (Build tools, below); a
build runs unseen and the status line follows its log. The program's icon is drawn by `src/icon.rs` and linked in by `build.rs`.

**Saves** (Settings, Saves). PlayVice shows one save: the one on the PC with the biggest save number, and of equal
numbers the largest saves folder, with what it calls itself (the text of its header), its save number and folder size, when it was last played and on which card, and whether the chosen
card has it or gets it at Play. IMPORT brings a save in from a folder (an export, a backup, another PlayVice,
LarpCity or Leila); LEILA FILE takes the `leila-saves.zip` that Leila's launcher exports (`unzip.rs` reads it:
its mark, save paths only, every file against its CRC). EXPORT copies the chosen card's `saves`, `storage` and
`settings.ini` into a new folder `PlayVice-saves-<card>-<time>`. Every other save on the PC (the other cards'
own, and what a Play or an import replaced) is under OLDER SAVES AND BACKUPS, closed until SHOW is pressed, with
COPY HERE to go back to one. What a card had goes to `data/<card>/save-backups/<time>` first, always.

**Safe copies** (`copies.rs`). Those backups are in PlayVice's folder and go when it goes. So at every start, and
after every game, a card whose `saves` or `storage` changed since its last copy is copied to
`Documents\PlayVice saves\<card>\<time>` (Linux: `~/.local/share/playvice-saves`; `PLAY_SAVE_COPIES` names another
folder, or `off`). The newest five of a card stay, and always the furthest. They count as saves on this PC: a card
without a save takes the furthest of them at its first Play, and a card with one asks first.

**Build tools** (Windows, `tools.rs`). Settings, Game, BUILD TOOLS shows Git, Rust, the C++ Build Tools and Python 3
(only Leila needs it), and INSTALL gets the missing ones with winget: the packages and options of `win-tools.ps1`. A
Play that has to build and misses one asks first and goes on by itself when they are there.

**NVIDIA** (Windows, `nvheap.rs`). SET starts the chosen build's own `nv-profile` as administrator: 2048 MB, or 1024 on
cards with less than 12 GB (Vodka has one size of its own). **SHADERS** (`shaders.rs`): `cache/pipelines` and
`cache/shaders` of each card, and on Linux the driver's `shadercache`, with their size and CLEAR. **COPY LOG**
(`help.rs`): version, PC, card and the two ends of the newest log on the clipboard, without the names of the user and
the PC. Nothing is sent.

**What follows you to a build** (`follow.rs`), so that an update is one Play:

- *The newest save.* larp keeps every write of a save as a folder `v<number>`, and the numbers only grow: their
  sum says how far a save is, also after a copy. The number alone is not enough: a game that is begun again in a
  build writes small saves under numbers that go on from the old ones. So the size of the saves folder counts too
  (it grows with the game): a folder that is clearly smaller (under 85% of the largest) is never the further one,
  and of the others the biggest number is, and of equal numbers the largest folder. A
  build without a save starts with the furthest one on the PC. When the chosen build has a save and another
  build's is further, that one comes along at Play without a question (ALWAYS, the setting since 1.3.0: one save
  for every card). On ASK, Play asks first: USE, KEEP THIS ONE (not asked again for that save) or ALWAYS THE
  NEWEST; on NEVER every card keeps to its own (`save_follow=` in `data/play.cfg`). The build's own save goes
  to its save-backups first.
- *Where saves are looked for.* In PlayVice's builds, in the builds of another PlayVice folder on the PC (an
  older one, a second copy: the start's search finds it, and the folder PlayVice uses when nothing is beside its
  program is always looked at), in LarpCity and Leila installs, in every save-backups folder, and in a copy put
  anywhere in PlayVice's `data` folder. A save from a backup or a copy, and a larger one under a lower number, is
  never taken over a build's own save without the question, also on ALWAYS.
- *The pipelines.* A build without a cache gets, before its first start, a copy of the cache of the build of its
  line (LarpCity's or Leila's) whose pipelines were written last, when the drive has room for it and 10 GB more.
- *Where it looks.* PlayVice's own builds (`data/`), the installs in the Library, and the LarpCity and Leila
  folders a search at every start finds in the usual places: the first two levels of each drive and of its
  `Games` folder, the desktop, the downloads and (Windows) the documents. It reads folder names only. An install
  of your own is never written to.

**While a game runs**: four seconds after the game's start PlayVice's window closes. The program stays, because
the game is its own start, and when the game ends it starts PlayVice again with what there is to say (how the
game ended). Settings, About, WHILE YOU PLAY turns that off (`close_playing=0` in `data/play.cfg`): then the window
stays, with Stop, the log and the frame rate.

**A game that is closed is over** (Linux, `run.rs`): each second a start looks whether the game's program and its
gamescope window are still among its processes. One of them gone for four seconds ends the start as Stop does.
Alt+F4 closes gamescope, and what was left of the start kept it "playing" until Stop was pressed.

**One PlayVice at a time** (`single.rs`): the window's start claims a port on the PC's own address (127.0.0.1;
the number follows from PlayVice's folder). A second start finds it taken, asks the first to bring its window to
the front, and ends. When something else holds that port, PlayVice starts without the guard.

**Our choices are yours to change**: PlayVice's own choices for a card (frame rate, and on NVIDIA under Proton
the upscaler, Reflex and frame generation) are written into the layer's settings file once, for options that are
at `default` there (`layers.rs`, `write_defaults`; `playvice-defaults.txt` beside the file remembers them). They
were environment variables before, and the layer's menu refuses to change an option a variable sets. Only a
build's very first start, before the layer has written its file, still gets them as variables.

**As its makers set it** (Settings, Graphics; `makers.rs`): USE puts a build's graphics options on what its makers
start it with: every option at `default` for LarpCity and Vodka, the values Leila's own launcher writes (2.1.0,
its preset "medium") for Leila. First person, the weather and rain fix, HDR, the language, the HUD, the overlays
and the sticks are left alone. The file from before is kept beside it (`playvice-before.ini`) and UNDO puts back
what USE changed; an option set to something else since keeps that. "New builds too" (`makers=1`) starts a new
build without PlayVice's own choices.

**Mods** (Settings, Mods; `mods.rs`). One folder for every build, `data/mods`, outside `layers/`, so a new version
of a build leaves it alone. LarpCity, Leila and Vodka load its `.dll` and `.asi` files by themselves before the
game starts. Vodka is told of it in `LARP_MODS_DIR`; the others get a link where they look: `layers/<build>/mods` on
Linux, a junction at `data/<card>/appdata/larp/mods` (`leila/mods`) on Windows. A mods folder that is there already
is the player's own and stays. A mod that is off has `.disabled` behind its name; a build the mods are off for
starts with `LARP_NO_MODS=1`. ADD takes a mod's zip as it was downloaded (a `mods` folder, files in `bin` or at the
top, script mods in `scripts/<mod>`), or a `.dll` or `.asi`; installers are never run, runtime and loader files are
refused, settings files that are there stay, a newer ViceHook is not replaced by an older one, and what is replaced
goes to `data/mods-replaced`. VISE's Windows bundle goes beside the chosen build's program, with switches for its
loader, plugins, scripts and packages; it is kept in `data/<build>/vise-kept` while a build is made anew and put
back after. In the closed sandbox on Linux a mod reaches neither the network nor the home folder.

**Updates**: a start looks at the update address for `latest.txt` (a version and, for each system, a program's
name and SHA-256). A newer program is fetched, checked and put in this one's place; it runs from the next start
and the old one is kept beside it as `<name>.old` until then. The address is `update=` in `data/play.cfg` (a
folder, an https address, or a branch of a git repository as `git+https://host/owner/repo.git#branch`; `off` for
none), else the one the program was built with (`PLAY_UPDATE_URL`), else nothing is looked up. `PlayVice --update` does the look by itself and says what it came to. A git branch on
GitHub is asked over https first (a public repository's files lie at raw.githubusercontent.com), so git is not needed on the PC; else it is
fetched with the PC's own git, so a private repository works for whoever may read it: git asks for the sign-in once. `launcher/make-update.sh FOLDER [LINUX-PROGRAM] [WINDOWS-PROGRAM]` fills such a folder.

PlayVice was called Play until 6 December 2026. Until 9 December 2026 it also had ibex (the build of the fork
this launcher began in), Leila V2, foxhound, miranda, ReVIctory, victory-linux-rdna4, Darner and a list of 28 more forks: they were
taken out, PlayVice is for LarpCity now. A fork of your own can still be added. Since 11 December 2026 Leila is
back as a card on both systems: its engine, larp with Leila's patches, started without Leila's launcher and kept
at Leila's newest release.

## Why it is useful

- **One install.** PlayVice starts larp the way its own scripts do: the same arguments, settings and files, and no
  limits of ours.
- **Versions side by side.** Each card has a folder of its own for saves, settings and caches (on Linux a Proton
  prefix of its own), so a version that changes a setting or a cache format cannot break another, and going back
  is a click.
- **It knows your PC.** System (Linux or Windows), the card's maker (NVIDIA or AMD) and Proton are found by
  itself.
- **Built from source, on your PC.** Nothing in PlayVice is somebody's unknown download: larp is compiled from the
  commits named in `sources.txt`, and NVIDIA's, AMD's and Microsoft's files are checked against a SHA-256 first.
- **Safer to try unknown code.** On Linux the game runs in a closed sandbox when bubblewrap is installed (no
  network, the home folder hidden except the game and the package). Windows has no such box.
- **Your own fork is one paste away.** Paste a fork's address in ADD A FORK OF YOUR OWN; it gets a line in the list and is
  built on its first Play.
- **ABOUT for each card**: what it is built from, what was measured, and what it needs.

No game files are in this repository or in PlayVice: you point it at your own copy (the folder with
`game_scarlett_master.exe`) on its first start.

## Install (Windows)

Double-click `install.cmd` in the repository's folder (`install.cmd [folder]`, default
`%USERPROFILE%\Games\PlayVice`). It checks the tools (Git, Rust, Visual Studio's C++ Build Tools) and offers to
install what is missing with winget, builds PlayVice, fetches NVIDIA's DLSS files, and adds PlayVice to the
Start menu and the desktop. That takes a few minutes once the tools are there.

No card is installed. Each is built from larp's source the first time you press Play on it, as on Linux:
PlayVice downloads the source and compiles it, once (a whole build of larp, so it takes a while), then starts it.
`launcher\build-all.cmd -Only cnf-130 [folder]` builds larp v1.3.0 ahead of time instead.

Not run on Windows yet: the scripts were written and tried on Linux (see "What is proven" below).

## Install (Linux)

```sh
git clone https://github.com/HighImArtist/PlayVice.git
PlayVice/install.sh             # or double-click install.sh and choose "run in terminal"
```

`install.sh [folder]` (default `~/Games/PlayVice`):

1. checks the tools (git, curl, unzip, python3, clang, bubblewrap, Rust) and offers to install what is missing;
2. builds PlayVice and puts it in the folder with NVIDIA's DLSS files;
3. gets what a fork's build needs once (cargo-xwin, and Microsoft's C runtime and Windows SDK, about 1 GB);
4. adds PlayVice to the application menu and the desktop.

That takes a few minutes. No card is installed: each is built from larp's source the first time you press
Play on it. `install.sh --all` builds larp v1.3.0 at once instead. Running
`install.sh` again updates PlayVice and keeps `data/`.

To play you also need Steam with Proton Experimental in its library, and for the game's own window gamescope
(optional).

Windows has the same in PowerShell: `install.cmd`, `launcher\build-all.cmd` and `launcher\build-fork.cmd`.

## The cards

None comes ready-made: each is built on your PC from larp's source, at the commit `sources.txt` names, by
`build-all.sh` (Windows: `build-all.ps1`):

| Card | What | Source |
|---|---|---|
| LarpCity 1.3.0 (Series S, Series X) | larp's release v1.3.0 (LarpCity): the build for your system and card (Linux/Proton, Windows NVIDIA, Windows AMD), with its replacement shaders and a data folder of its own | https://github.com/larpcity/larp |
| LarpCity 1.3.1 RC4 (Series S, Series X), Windows | Windows only: larp's release candidate v1.3.1-rc.4, built from its source on a first Play by the part `cnf-131` of `build-all.ps1` (tags `v1.3.1-rc.4` for NVIDIA, `v1.3.1-amd-rc.4` for AMD). Its own data folder (`data\cnf-131`), which starts with the saves, settings and pipelines of the build before it | https://github.com/larpcity/larp/releases |
| Leila (Series S, Series X) | Leila's engine, which is larp at the commit Leila names, renamed, with Leila's patches (2.1.0, "Leila Winter", 10 Dec 2026: v1.3.0 and 26 commits of larp's Windows line, 41 patches). Built on a first Play by the part `leila` of `build-all` and started by PlayVice as a LarpCity card is (`run <game> --execute`, its variables are `LEILA_...`), without Leila's launcher, whose window is not built. On Linux the way Leila's own `engine/build.ps1` makes it, with cargo-xwin; larp's Linux / Proton work is not in it. On Windows by that script itself; a Leila that is installed already is used where it stands. The cards follow Leila's releases. See "Leila" below. | https://github.com/tshadofr/Leila |
| Vodka (Series S, Series X) | Vodka v0.6.3 (skuza, 12 Dec 2026), a fork of larp for Windows and NVIDIA cards, unchanged: its program `vodka.exe`, built on a first Play by the part `cnf-vodka` of `build-all` the way Vodka's own `scripts/build-release.ps1` builds it, and started by PlayVice as a LarpCity card is (`run <game> --execute [--console series-s]`, larp's own variable names). Its own data folder (`data/cnf-vodka`); its pipelines are its own, a save comes over as for any build. Vodka's launcher window is not built; of what it downloads, NVIDIA's Streamline (which Vodka's DLSS frame generation goes through) and, on Windows, SDL3 are beside the program, MFG-Unlocker and XeSS are not fetched. The card stays at the release `sources.txt` names. Vodka is made for Windows; on Linux it runs under Proton as a Windows program, which its maker does not support. Tried on 12 Dec 2026 on Linux under Proton (RTX 5060 Ti), in starts without a window that loaded a save: in the world for 15 minutes at about 29 frames a second without frame generation; with DLSS frame generation at 3x Streamline reported three frames presented for each of the game's in 47 of 49 reports ten seconds apart (the other two at the start); the log shows it forwarding a DualSense's trigger effects. Under Proton Streamline writes one error line a frame into the log (`setDynamicMFGParams failed`, a call Proton's NVIDIA layer does not have), about 30 MB an hour; the game goes on. `build-all.ps1` was run under PowerShell 7 on Linux only. Not played by hand with this build, and not tried on Windows. | https://github.com/skuza-oss/vodka |
| Sniff (Series S, Series X), Linux | PlayVice's own test build: LarpCity v1.3.1's source for Linux / Proton, unchanged, built by the part `cnf-sniff` of `build-all.sh` with other build settings. Experimental: see "Sniff" below for what was measured | https://github.com/larpcity/larp |
| LarpCity 1.3.1 RC4 (Series S, Series X) | Linux only, and only in a package that has `layers/cnf-rc`: larp's release candidate as downloaded | https://github.com/larpcity/larp/releases |

The Settings page has, for every LarpCity card (under Game and Controls):

- "BUTTON ICONS": AUTO, PLAYSTATION, XBOX or KEYBOARD (every LarpCity card; `LARP_PROMPTS`). larp picks the icons once, a
  moment after it starts, and under Proton a controller that is plugged in can be missing at that moment: the game
  then shows keyboard keys for the whole session. So AUTO is decided by PlayVice when Play is pressed, from the
  controllers Linux lists: a PlayStation one gives PlayStation icons, another one Xbox icons, none leaves it to larp.
  The other three are shown whatever is connected.
- "Weak graphics card: more speed, less picture" (off unless ticked; every LarpCity card, Linux and Windows). It passes
  larp's own performance preset for one start: the picture rendered at a third of its size each way
  (`LARP_UPSCALER_SCALE=ultra performance`) and textures two levels coarser (`LARP_TEXTURE_DETAIL=2 levels down`).
  It costs picture. larp's settings file is not written, so what you set with F10 comes back when the box is off. Series S
  is the profile for a card with 8 GB or less.
- "Textures in lasting heaps (larp's opt-in fix)" (Linux only, off unless ticked; `cnf_heaps`
  in `data/play.cfg`): passes `LARP_TITLE_TEXTURES_IN_HEAPS=1`, larp's switch against card faults after a texture
  is freed. Unset, larp says, nothing changes.
- On Linux with an NVIDIA card every LarpCity card is started with `DXVK_NVAPI_DRS_SETTINGS=0x1ABC0F=0x80000000`: larp's
  "NVIDIA shader heap" row (F10) then reads 2048 MiB at every start. larp's own way of setting it writes NVIDIA's
  settings store on Windows, which Proton refuses, so the row fell back to 512 MiB. It changes what larp shows and
  warns about; the Linux driver has no such setting.
- A PlayStation controller as it is (Linux, every card): the game runs in a sandbox, and Wine shows it a
  DualSense as an Xbox controller, so no card ever got its adaptive triggers. PlayVice now lets the sandbox see
  the report device (`/dev/hidraw*`) of each DualShock 4, DualSense and DualSense Edge that is connected when Play
  is pressed, and tells Proton to hand it over as it is (`PROTON_ENABLE_HIDRAW`). larp, Leila and Vodka read it
  themselves then, as they do on Windows: triggers, light bar, touchpad. The controller has to be connected
  before Play. Checked on 12 Dec 2026: with it, a start's log says "PlayStation pad connected" for a DualSense
  Edge over USB, which no start said before. The fine vibration (haptics) is something else: it needs the
  controller's sound device with four channels, which Linux gives only in its Pro Audio profile.
- "Touchpad click switches first person" (Linux only, on unless unticked; `cnf_touchpad` in `data/play.cfg`): a
  click on the touchpad of a DualSense or DualSense Edge presses F7, larp's key for the title's first-person view.
  PlayVice reads the click from the controller's own reports and presses the key on a keyboard it makes for it.
  While the game runs, the touchpad's pointing device is switched off in KWin (it moved the mouse in the game) and
  switched back on after.

A release candidate of larp can stand beside these as cards of its own ("LarpCity 1.3.1 RC4"): the files of
its official Linux package in `layers/cnf-rc` (`bin/larp.exe` named `bin/larp-linux.exe`, with a `d3dcompiler_47.dll`
beside it), unchanged and not built here. The cards show only when that folder is there. Everything it writes
is in `data/cnf-rc`, which starts on its first Play as a copy of the 1.3.0 card's saves, settings and shader caches
(once, with the Proton prefix's driver cache), and each start's output is in
`data/cnf-rc/logs/play-<card>-<time>.log`, kept through a batch file as larp's own `linux/run.sh` does.

larp v1.3.0 ("LarpCity 1.3.0, Series S" and "Series X", `layers/cnf-130`) is there on both
systems. A first Play builds it from larp's source at the commit its package for the system and card names
(`build-all --only cnf-130`, with the keys `cnf-130-linux`, `cnf-130-nvidia` and
`cnf-130-amd` of `sources.txt`). Everything it writes is in `data/cnf-130`. Its first start translates every shader again, once: v1.3.0 changed the
cache keys. The experimental own builds of larp
(v1.2.0, v1.2.4 and v1.2.6 RC1 with our changes) were taken out on 8 December 2026: side by side they played the
same as larp's release candidate. The card for larp v1.2.4 followed on 9 December 2026, and the release candidate's
cards went from v1.2.6 RC1 to v1.3.1 RC2 the same day.

Frame generation and the frame cap stay yours (F10).

### New releases of larp

`larp.rs`. At each start, beside the window's work, larp's tags and release branches are read with `git ls-remote` from both
places larp is at: its own site, `https://git.larpcity.xyz/larpcity/larp`, where its releases come out first, and
`https://github.com/larpcity/larp` (no download, no account). What either has counts, so one of them being away
does not stop the look. A final release's tag counts only once one of the two lists it as a published release
(asked with the system's `curl`): larp's makers set such a tag before the release is out. The source of a card is
downloaded the same way: `sources.txt` names both addresses and the first that has the commit is used. larp tags a release `v1.3.0`, a candidate `v1.3.1-rc.4`, and the builds for AMD cards and
for Linux `v1.3.1-amd-rc.4`, `v1.3.1-linux-rc.4`; any other tag is passed over. What this PC's build has after the
cards PlayVice has itself (Windows: 1.3.1 RC4; Linux: 1.3.0, or 1.3.1 RC4 in a package with `layers/cnf-rc`) is kept
in `data/larp-releases.txt`, and the newest of them gets two cards (`cnf-1-3-2-rc-1-s`, `-x`), as does every one
that is built already. `PlayVice --releases` does the look by itself and prints it.

A final release is taken from its own branch, not from a tag: `release/v1.3.1`, `release/amd-v1.3.1`,
`release/linux-v1.3.1` (the look reads `refs/tags/v*` and `refs/heads/release/*`). Since v1.3.1 larp publishes one
release for every build under the one tag `v1.3.1`, so the AMD and Linux builds have no tag of their own, and on
the day it came out larp's own site still held an older tag of that name. The branch's head is what the packages
are built from, so it is the commit; a tag of the same release gives way to it, and it counts once `v1.3.1` is a
published release. In `data/larp-releases.txt` such a release is `v1.3.1-linux` or `v1.3.1-amd`. A card that was
built from another commit than its release's (BUILD.txt) is built again at Play.

The card is built by the part `larp-release` of `build-all.sh` / `build-all.ps1`: larp at `PLAY_LARP_COMMIT` (the
commit the tag names) into `layers/PLAY_LARP_FOLDER`, with the recipe of the release PlayVice was made for. It is
started as the other LarpCity cards are, with a data folder of its own that begins as a copy of the newest older
card's. Tried on Linux by building `v1.3.1-linux-rc.4` this way; the Windows script's part is not run here.

### A new stable release is your choice

`offer.rs`. PlayVice finds new releases by itself, but it does not take a final release without a word. When a
final release of LarpCity, Leila or Vodka is out that came after what the chosen card runs, Play asks first: the
release's name, what can go wrong (it may run worse on this PC; a long build from source and several GB of disk;
pipelines made again; for Leila and Vodka, no way back to the old engine), and three answers:

- **UPDATE**: LarpCity's release has a card of its own, and that card is played (it builds on its first Play; the
  card that was played stays, with its saves and caches). Leila's or Vodka's release is built and takes the
  engine's place.
- **NOT NOW**: the chosen card starts; the next start of PlayVice asks again.
- **SKIP THIS RELEASE**: the chosen card starts and this release is not asked about again. LarpCity's release
  keeps its card in the Library.

The answer is a line in `data/update-choices.txt` (`larp v1.4.0 yes`); delete the line to be asked again. Release
candidates are not asked about: a LarpCity candidate only gets a card, a Leila candidate is passed over. Tried on
Linux: the answers' file by tests, the question as a design picture; no final release after the cards exists yet,
so it has not come up by itself.

### Which drive it uses

Settings, Game, STORAGE, on both systems:

- **PlayVice's folder** (`layers/`, `data/`, `nvidia/`, `scripts/`, the link `source`): MOVE takes it to a folder the
  player picks and starts PlayVice again (`store.rs`). A rename on the same drive; on another one a copy that is
  counted and compared before a file `root.txt` in the first place names the new folder, and only then are the
  originals removed. A failure before the end leaves the old place as it was. `place()` in `main.rs` follows
  `root.txt` at every start (not when `PLAY_ROOT` names the folder); a folder that is not there (a drive that is not
  connected) is said in the status line and the first place is used. On Linux a drive that keeps no links is refused.
- **The download folder**: the build scripts keep sources, downloads and build output in `PLAY_WORK`. PlayVice
  always names it: `work=` of `data/play.cfg` (CHANGE: a folder `play-build` in the folder picked), else `PLAY_WORK`
  of the environment, else the scripts' usual place (`~/.cache/play-build`, `%LOCALAPPDATA%\play-build`) when that is
  on the drive PlayVice's folder is on, else `play-build` in PlayVice's folder (`layers::work_for`), which moves with
  it. Nothing PlayVice builds lands on another drive than its own unless the player says so. On Windows a build also
  gets `CARGO_HOME`, `RUSTUP_HOME` and `TEMP` in that folder: the packages cargo fetches, the compiler a source asks
  for (rustup installs it there) and the compiler's temporary files. rustup and cargo themselves are found on PATH
  as before (tried on Linux with both homes in an empty folder). The Linux scripts keep Rust's own places.
- **Old downloads**: a `play-build` in the usual place that is not the one in use is shown with its size and DELETE.

What an update fetches is kept in `data/update` (it was in the system's temporary folder).

### An install the player already has (Windows)

`installs.rs`. LarpCity as its makers pack it (a folder with `bin\larp.exe`, and `cache`, `data` beside `bin`)
becomes two cards (Series S, Series X) that are started where it stands: its program, its pipeline cache, its saves
and settings. Nothing is copied, made or deleted in it, and none of PlayVice's defaults are passed. They have the
start PlayVice's own LarpCity cards have, with `LARP_CACHE_DIR` and `LARP_DATA_DIR` at the install's folders, as its
`3-Play-...bat` files set them. The start's search puts one it finds in the Library by itself, once
(`data/installs-seen.txt` remembers it, so one that was removed stays out); any other is added in the Library (ADD
A GAME YOU ALREADY HAVE). Both write its folder to `data/installs.txt`; REMOVE takes the line out again.

Leila with its own launcher (`engine\leila.exe`, by default in `%LOCALAPPDATA%\Leila`) is found by itself (from
`%APPDATA%\Leila\config.json`) or added the same way. It gets no card of its own: Leila's cards use it (next
section).

### Vodka

The cards Vodka, Series S and Series X (`cnf-vodka-s`, `cnf-vodka-x`; folder `cnf-vodka` in `layers/` and
`data/`). Vodka is larp with its maker's changes and keeps larp's names, so the cards are LarpCity cards with
another program: `vodka.exe run <game> --execute [--console series-s]` with `LARP_CACHE_DIR`, `LARP_DATA_DIR` and
the other variables a LarpCity card gets. The part `cnf-vodka` of `build-all.sh` / `build-all.ps1` builds it from
`vodka.git` at `vodka.commit` (`sources.txt`; `PLAY_VODKA_COMMIT` names another commit) with larp's recipe, and
puts beside it what a LarpCity package carries. On Linux its copy of libopus needs two things a build on Windows
does not: a header under the name its code uses (`vodka.case`) and a compiler flag (`vodka.cl`); both are given
to the compiler from outside, the source is not changed.

**Releases** (`leila.rs`, which holds both forks whose card follows its releases). Each start reads the tags of
Vodka's repository and keeps them in `data/vodka-releases.txt`. A release after v0.6.3 is asked about at the
card's next Play, as Leila's is: after a yes it is built on that Play, once, at the tag's commit
(`PLAY_VODKA_COMMIT`, `PLAY_VODKA_NAME`), and takes the place of `layers/cnf-vodka` when its build ends well. A
build that fails leaves the Vodka that is there (`data/vodka-update.txt` keeps it from being tried at every
Play). The files beside the program (Streamline, SDL3, DLSS) stay the ones `sources.txt` names. Tried by tests
and by `PlayVice --releases` against Vodka's repository; no release after v0.6.3 existed on 12 Dec 2026, so a
real update has not run yet.

### Sniff

The cards Sniff, Series S and Series X (`cnf-sniff-s`, `cnf-sniff-x`; folder `cnf-sniff`; Linux only). Sniff is
where a change is tried before it is said to help: the three stock cards (LarpCity, Leila, Vodka) are built as
their makers build them, and Sniff is the only card that differs. It is LarpCity's source at `sniff.commit`
(`sources.txt`), not changed, built with `sniff.lto` and `sniff.units` (fat link-time optimisation and one codegen
unit, as Vodka's maker builds Vodka), and with a play profile when `sources.txt` names one (`sniff.pgo.url`,
`.sha256`, `.commit`; the profile is used only for the commit it was recorded on). It has a data folder of its
own; its first start copies the saves, settings and pipelines of the newest LarpCity card.

What was measured (12 and 13 Dec 2026; RTX 5060 Ti 16 GB, i5-12400F, Proton Experimental). Every run starts
without a window from the same copy of one save and stands still in the city for seven minutes, frame generation
off. The layer reports its frame rate every five seconds; a report counts from a minute after arriving, and only
when every other program on the PC together used under 3% of the processor in those seconds. A run with fewer
than twelve such reports is left out (13 of the 24 runs: something else was working on the PC, or the run ended early).

| Build | Runs that count | Frames a second (each run's middle value) | Draws a frame |
|---|---|---|---|
| LarpCity 1.3.1 as its makers build it | 3 | 28.8, 28.9, 31.4 | about 3,700 |
| Vodka 0.6.3 as PlayVice builds it | 2 | 32.9, 34.9 | about 5,100 |
| Vodka 0.6.3 without the Streamline files | 3 | 32.8, 33.9, 34.1 | about 5,100 |
| Sniff: fat link-time optimisation, one codegen unit | 1 | 29.4 | about 3,600 |
| Sniff: the same with a play profile (recorded in that scene) | 1 | 33.4 | about 3,700 |
| LarpCity 1.3.1 with `LARP_COPY_MEMO=1` | 1 | 27.7 | about 3,800 |

- Vodka is faster than LarpCity 1.3.1 here: every Vodka run is above every LarpCity run, about 34 against about
  29 to 31, while it draws more. What makes it differ is in its code (about 80 of the 104 files of the graphics
  layer differ), not in how it is built, and none of that code is in Sniff.
- The Streamline files PlayVice adds to Vodka (for DLSS frame generation) cost nothing that this shows.
- Sniff is not shown to be faster or slower: one run each, and LarpCity's own three runs lie 2.6 apart. The
  profile is not shipped. LarpCity's opt-in switches (`LARP_COPY_MEMO`, `LARP_WAIT_SPIN_US`,
  `LARP_DESCRIPTOR_STRIPES`) are not set: none is shown to help.
- Of these starts, 3 of 8 of Vodka and 2 of 18 of LarpCity's code ended by themselves within two minutes of
  loading the save, each time an error in the title's own code. All of them are starts without a window that load
  the same save; whether it happens in play is not known.

### Leila

`leila.rs`. The cards Leila, Series S and Series X start Leila's engine as a LarpCity card is started:
`leila.exe run <game> --execute [--console series-s]` with `LEILA_CACHE_DIR`, `LEILA_DATA_DIR` and the other
variables a LarpCity card gets, named `LEILA_...`. Leila's launcher is not needed, not started, and its choices
(resolution, DLSS or FSR, frame generation, frame cap) are not read: they are set in the game's own menu (F10).
Until 1.0.10 a Leila install had a card that used the launcher's command (`play ...`); that card is gone.

- **The engine.** `layers/leila`, built on a first Play by the part `leila` of `build-all`. On Windows that part
  fetches Leila's repository at the release's commit and runs Leila's own `engine\build.ps1` (which needs Python 3
  as `python`; the script offers it through winget with the other tools), so what it makes is what Leila's package
  carries: `leila.exe`, `shader-replace`, `SDL3.dll`, `amd\`. When a Leila install is on the PC and PlayVice has
  built none yet, that install's `engine\leila.exe` is started instead and nothing is built.
- **Pipelines, saves, settings.** With a Leila install on the PC (Windows) the cards use its `cache` and `data`
  where they stand, so nothing is compiled or set up again, and its `nvidia` folder for DLSS. Without one:
  `data/leila`, and PlayVice's `nvidia` folder (the part fetches it when it is missing).
- **Releases.** Each start reads the tags of Leila's repository (`vX.Y.Z`; `git ls-remote`, no account) and keeps
  what it finds in `data/leila-releases.txt`. A release after 2.1.0 is asked about at the card's next Play (see "A new stable release is your choice"); after a
  yes it is built on that Play, once, at the
  tag's commit (`PLAY_LEILA_COMMIT`, `PLAY_LEILA_NAME` for the part), and takes the place of `layers/leila` when
  its build ends well. A build that fails leaves the engine that is there and the game starts with it; it is not
  tried again for that release (`data/leila-update.txt`; UNINSTALL on the card and Play builds the newest again).
  A release whose source is made another way stops that build with what it could not do. `PlayVice --releases`
  shows what the look finds.

On Linux the card and its build ran before this; the release follow-up was tried with a made-up tag. On Windows:
the script's steps were run under PowerShell 7 on Linux with a stand-in for the compiler (fetch, Leila's script,
its 41 patches, SDL3 and FidelityFX fetched and checked, the record); not run on a Windows PC here.

### A fork of your own

Paste its address (`https://...`) in ADD A FORK OF YOUR OWN and press ADD, or run
`launcher/build-fork.sh <address>`. It is remembered in `data/own-forks.txt` (same form as `forks.txt`), gets a
card, and is built at its newest version on its first Play. It has to be built like a VIctory fork: a Cargo
workspace with the program in `apps/`.

`forks.txt` is the list of forks for everybody: a fork there is a card that builds on its first Play, and costs
the launcher one line of text. Since 12 December 2026 it has two, at their newest release: VIctory-SandBar 0.3.2
and ReVIctory 0.9.0 (made for AMD cards). Both were built here by `build-fork.sh` and started once without a
window under Proton on an NVIDIA card: SandBar drew its frames for 150 seconds (its own log), ReVIctory opened
its picture and ran for 150 seconds without a crash record (it has no log of its own to read under Proton).
Neither was played. victory-bogdy 2.1.0 is not listed: its build needs the Windows SDK's `rc.exe` for its icon,
which a build on Linux does not have, and its source is not changed here. The runners that are downloads of a
ready-made program and not a source to build (Darner, FoxHound) are not listed either. The 28 forks listed
until 9 December 2026 stay out.

### How a fork is built

`launcher/build-fork.sh <fork>` does it by itself; PlayVice runs the same script. On Windows it is
`launcher\build-fork.cmd <fork>` (`build-fork.ps1`, with `-Newest`, `-At`, `-Rebuild`, `-Install <folder>`).

```sh
launcher/build-fork.sh                  # the list, and asks which one
launcher/build-fork.sh <fork>           # builds that fork
launcher/build-fork.sh list             # the forks and which are built
launcher/build-fork.sh --newest <fork>  # its newest source instead of the commit its line names
```

1. The source is downloaded with git into `~/Games/forks/<fork>/src` (never changed), at the commit its line
   names. Git sends no login to a fork's address.
2. Its Rust packages are downloaded, then the program is compiled for Windows with `cargo xwin` (the fork's own
   Rust version). Both run in a closed box (bubblewrap): only the fork's folder can be written, the home folder
   is not there, and the compile step has no network.
3. The program, Microsoft's `d3dcompiler_47.dll` (checked) and `BUILD.txt` go to `<fork>/bin`. `BUILD.txt` names
   the commit and how the fork is started (`play <game>` or the older `run <game> --execute`) and its settings
   prefix; PlayVice starts it from that.
4. With `--install <PlayVice folder>` the result is copied to `layers/<fork>/`.

A build takes two to five minutes on a six-core PC and about 1 GB of disk per fork.

On Windows the steps are the same with three differences: the program is compiled with Windows' own tools
(`cargo build`, Visual Studio's C++ Build Tools), there is no closed box (the fork's build scripts run as you,
as the fork itself does when you play it), and `d3dcompiler_47.dll` is not copied because Windows has it. The
forks are kept in `%LOCALAPPDATA%\play-build\forks`. Forks marked Linux only are not offered.

What is proven of the Windows scripts: they have not run on Windows. On Linux, run by PowerShell 7 with
`cargo xwin` in the place of Windows' `cargo`, `build-fork.ps1` downloaded, compiled and installed a fork, and
`build-all.ps1 -Only` made the same files as `build-all.sh` for NVIDIA's files and built LarpCity's two Windows
programs from their source (6 December 2026, larp v1.2.0). `PlayVice.exe`, asked under Wine what it would start
for a card that is not built, names the right PowerShell command. What only Windows can show is not proven:
Windows PowerShell 5.1 itself, the winget installs, Visual Studio's compiler, `dxc.exe` of the Windows SDK on
LarpCity's shaders, and a build started from the PlayVice window.

What is proven of LarpCity built from source (on this project's Linux PC):

- 6 December 2026, larp v1.2.0: its three programs build (Linux/Proton by `build-all.sh`, Windows NVIDIA and
  Windows AMD by `build-all.ps1` with `cargo xwin`), and each prints its version under Proton. Their replacement
  shaders are the same sets as in LarpCity's v1.2.0 packages: the same files, and every compiled shader is the same
  code (176 of 176, 174 of 174 and 176 of 176), with another name stamp of the compiler in it.
- 7 Dec, larp v1.2.4 (its card was taken out on 9 Dec): the Linux/Proton program built, printed its version
  under Proton, and its replacement shader set had the same 247 files as the release's.
- v1.3.0 (`--only cnf-130`, 9 December 2026): the Linux/Proton program builds with `build-all.sh --only cnf-130`,
  and its replacement shader set has the same 247 files as the release's. Its two Windows programs are not built
  or tried yet.
- The programs are not byte for byte the released ones (another build PC and linker).

## Build everything at once

```sh
launcher/build-all.sh [folder]                    # Linux (default folder: PlayVice/ beside the repository)
launcher/build-all.sh --only cnf-130 [folder]     # one part: launcher, launcher-windows, nvidia, cnf-130
launcher\build-all.cmd [folder]                   # Windows: double-click, or from a command prompt
launcher\build-all.cmd -Only cnf-130 [folder]     # Windows, one part: launcher, nvidia, cnf-130
```

- LarpCity is compiled from its source at the exact commit in `sources.txt`; nothing in it is changed.
- LarpCity: the program for your system and card, from the commit LarpCity's release names for it (its `linux-test`
  branch for Linux/Proton, `main` for Windows NVIDIA, `amd-test` for Windows AMD), built the way larp says
  (`linux/build.sh` on Linux, for a processor with AVX2; `cargo build --release -p larp` on Windows). Its
  replacement shaders are compiled from the same source by Microsoft's `dxc`: on Linux version 1.8.2502, the
  version LarpCity's release was compiled with; on Windows the one in the Windows SDK.
- What cannot be built comes from its maker, each file checked against the SHA-256 in `sources.txt`: NVIDIA's
  Streamline and DLSS, AMD's FidelityFX, Microsoft's Direct3D 12 runtime, `d3dcompiler_47.dll` and `dxc`. They
  are the same files LarpCity's own releases carry. Microsoft's Visual C++ runtime DLLs, which LarpCity's
  package has beside its program, are not fetched: Proton has its own, and on Windows PlayVice asks for the
  installed one.
- A full first run downloads about 1 GB and compiles PlayVice and LarpCity: count on half an hour or more, and
  several GB in the work folder (`PLAY_WORK`, default `~/.cache/play-build` or `%LOCALAPPDATA%\play-build`).
  Later runs reuse sources, downloads and build output. A package folder that exists keeps its `data/`.
- Linux needs git, curl, unzip, python3, clang and rustup; the script says which are missing and installs
  cargo-xwin itself. `JOBS=` and `NICE=` set how hard it works (default: all threads, nice 10).
  `PLAY_TOOL_PATH` names folders with clang and the linker when they are not system packages.
- Windows needs Git, rustup and Visual Studio's C++ Build Tools; PlayVice's window, or the script, installs them with winget after a yes.
  It makes `PlayVice.exe` only. LarpCity's shaders need
  `dxc.exe`, which the Windows SDK of the Build Tools has.

To move a card to another version of larp, change its commits in `sources.txt`.

## Build PlayVice alone

```sh
cd launcher
cargo build --release                                              # Linux: target/release/playvice
cargo xwin build --release --target x86_64-pc-windows-msvc         # Windows: .../release/playvice.exe
```

PlayVice is written in Rust (eframe/egui). It is a workspace of its own, so building the translator never
builds the window toolkit. The Linux program needs glibc 2.35 or newer (Ubuntu 22.04, Mint 21, Fedora 36,
Debian 12 or newer, Arch); `playvice.exe` carries Microsoft's C runtime itself.

## The package folder

```
PlayVice, PlayVice.exe, icon.png
source                                    a link to this repository: PlayVice builds missing forks with its scripts
layers/cnf/bin/                           LarpCity, built from its source: larp-linux.exe with shader-replace/
                                          (Linux), or on Windows larp.exe with shader-replace-nvidia/, or
                                          larp-amd.exe with shader-replace-amd/; dlss/, fsr/ and D3D12/ from
                                          NVIDIA, AMD and Microsoft
layers/cnf-130/bin/                       larp v1.3.0, the same way
layers/cnf-rc/                            larp's release candidate as downloaded (Linux), when it was put there
layers/<fork>/                            a fork of your own: its program, d3dcompiler_47.dll, BUILD.txt
nvidia/                                   NVIDIA's Streamline and DLSS DLLs (sl.*.dll, nvngx_dlss*.dll)
data/                                     made by PlayVice: saves, caches, prefixes, logs, play.cfg, own-forks.txt,
                                          installs.txt (the folders of installs added by hand)
```

A card whose files are not there shows "BUILDS ON FIRST PLAY" (with the repository on the PC: the folder or
link `source` in the package on Linux, the folder `source.txt` names on Windows) or "NOT IN PACKAGE". `d3dcompiler_47.dll` (Linux only) is Microsoft's, from the Windows SDK's Redist folder (taken from the
SDK's NuGet package): Wine's own cannot compile the helper shaders larp makes.

## Cores and threads (THIS PC)

Settings, This PC shows what PlayVice found (the processor with its cores and threads, the memory, the
card and its memory) and has one choice:

- **AUTOMATIC** (the default): PlayVice fits a start to the PC.
  - A game gets every processor thread: nothing is set, the start is as it was before this box.
  - A build takes every thread but two, and no more jobs than one for every 3 GB of memory (a rule of thumb for
    the Rust compiler, not a measurement), at the lowest priority.
  - LarpCity's stream budget is LarpCity's own (since v1.3.0 it lowers it by itself on a card with less than 10 GB,
    to about a third of the card's memory). PlayVice names one only when `cnf_stream_budget` in data/play.cfg does.
    (Until 1.0.16 a card with 8 GB or less got `--stream-budget 2000`, which is under what LarpCity takes there.)
- **BY HAND**: "Cores for a game" takes that many cores, the fastest first (on a processor with big and small
  cores, the big ones), with every thread of each core or one. "Threads for a build" is the compiler's number of
  parallel jobs. Nothing else is chosen for you.

How a game is held to its cores:

| System | How |
|---|---|
| Linux | `taskset` in front of the whole start line, so every process of the start stays on those processors, and Proton's `WINE_CPU_TOPOLOGY`, so the game sees only that many processors and makes that many worker threads. LarpCity's storage workers follow the number. |
| Windows | the game's process is held to those processors (its affinity), and so is what it starts. It still sees every processor, so it may make more worker threads than it has processors for. Processors past the first 64 are not counted. |

A build gets its number as `JOBS` (build-all and build-fork take it on both systems).

What is proven (6 Dec 2026): on Linux with Proton Experimental 11.0-20261203b, a test program started through
PlayVice's whole start line (sandbox, gamescope, Proton) saw 4 processors with 4 cores set and 12 on automatic.
The Windows side ran under Wine only: the processor, memory and cores were read rightly and the started program
was held to processors 0, 2, 4 and 6. Nothing of it has run on a real Windows, and whether fewer threads make any
fork faster or slower has not been measured.

## Settings (data/play.cfg)

PlayVice writes this file itself; all keys are optional.

| Key | Meaning |
|---|---|
| `game_dir` | the folder with `game_scarlett_master.exe` (or the one above it) |
| `last` | the card chosen last |
| `proton` | a Proton folder to use instead of the one PlayVice finds |
| `sandbox`, `gamescope` | `0` to start without them (Linux) |
| `cnf_stream_budget` | LarpCity's `--stream-budget` in megabytes. Not set: LarpCity takes its own, which on a card with less than 10 GB is about a third of the card's memory (its setup guide names `2500` for 8 GB cards) |
| `fit` | `auto` (the default) or `hand`: Settings, This PC |
| `cores`, `core_threads` | by hand: how many cores a game gets, and `all` or `one` thread of each |
| `build_threads` | by hand: the parallel jobs of a build |
| `cnf_weak` | `1`: the weak-card preset (Settings, Game) |
| `mods_off` | the builds that start without mods, by their data folder, with spaces between (Settings, Mods) |
| `makers` | `1`: a new build starts with its makers' settings, without PlayVice's own choices (Settings, Graphics) |
| `cnf_prompts` | The button icons (Settings, Controls): `auto` (from the controller Linux lists when Play is pressed), `playstation`, `xbox`, `keys` |
| `cnf_heaps` | `1`: "Textures in lasting heaps" (Settings, Game; Linux) |
| `cnf_touchpad` | `0`: a DualSense touchpad click no longer switches first person in the LarpCity cards (Linux; on unless 0) |
| `source` | this repository on the PC, when the package has no `source` folder or link (without either, the scripts inside the program are used; so too when the package's `source` is of an earlier PlayVice than the program, as after an update of PlayVice.exe alone) |
| `update` | where a start looks for a newer PlayVice: a folder or an https address; `off` for none |
| `fps_counter` | the layer's own frame counter in the game from the start: `mini`, `medium`, or `off` (the default) |
| `motion` | `0`: the window stands still (Settings, About) |
| `colours` | the set of colours (Settings, About, LOOK): `eve` (the default), `gingerbread`, `snowfall`, `candy` |
| `size` | how large the window's content is drawn, in percent (LOOK): `85`, `100` (the default), `115`, `130` |

LarpCity keeps what you set in its own menu (F10): PlayVice passes its defaults for the frame-rate cap, the
upscaler and its mode, frame generation and Reflex only while LarpCity's settings file has no value for them.

## From the command line

- `PlayVice --print <fork>`: what a start would run (a build first, when the fork is not there), without running it.
- `PlayVice --build <fork>` (Linux): builds a fork that is not in the package yet, in the terminal.
- `PlayVice --test <fork> <seconds>` (Linux): a start without a window and with a sound device that plays
  nothing, stopped after the given seconds; prints what each step did.
- `PlayVice --recommend <card> [--apply]`: asks the card's build what it recommends for this PC and prints the
  answer. LarpCity has that since v1.3.1 (`larp recommend`): a table of the settings players report work best on
  each kind of card, by its memory (6, 8, 12 or 16 GB), each line with the reports behind it. PlayVice starts the
  build with `recommend <game>` in the place of `run <game> --execute`, without a window (a few seconds).
  `--apply` has the build write those lines into its settings file. Settings, Graphics, FOR THIS PC has the same
  as SHOW and APPLY. PlayVice adds no table of its own. Tried on Linux with LarpCity 1.3.1 on a 16 GB card: it
  answered in 5 seconds and APPLY wrote the one line it named. What the table says for a 6 or 8 GB card was not
  tried here; Vodka 0.6.3 and Leila 2.1.0 do not have the command, and the row then says so.
- `PlayVice --measure <card> [seconds]` (Linux, LarpCity-like cards): the same start, made into a measurement.
  It presses A through the game's first menu so that the save it offers loads (larp's own scripted controller
  input, `LARP_INPUT_SCRIPT`), stands still, and stops after the seconds given (200 when left out). Frame
  generation is off and the frame cap is 60 for that start only; no settings file is written. The frame rate is
  read from the layer's own log lines once the world is drawn, printed, and kept as a line in
  `data/measure.txt`; the log is kept as `measure-...` so that "Last session" stays what was played. The MEASURE
  button under Settings, This PC does the same and lists the last six. It measures one standing scene at the
  save's place, which is the same from run to run and so fit for comparing two builds or a setting before and
  after; it is not the frame rate of driving through the city. Two runs of one build can differ by 10% and
  more (traffic and people in the scene change, and so does whatever else the PC is doing), so measure each side
  several times and trust only a difference that is larger than that.
- `PlayVice --log`: prints the text COPY LOG copies.
- `PlayVice --icon <file.png>`: the icon, for a desktop shortcut.

## Licences

GPL-3.0-or-later, as the layers it starts. The fonts in `assets/` are Lilita One,
Berkshire Swash and Barlow, under the SIL Open Font License (`assets/OFL-*.txt`). Everything in the window is drawn by
the code; nothing of the game's art is used.
