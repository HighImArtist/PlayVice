PlayVice
========

One launcher for the builds of the title's compatibility layer: Vodka Continued, VIctory Suspect, LarpCity and
Leila, and for AMD cards PengVIn (Linux) and WingVIn, its Windows port. None of them is in here: PlayVice gets the
one you pick the first time you press Play on it. No game files are in here either: you need your own copy
of the game (the folder with game_scarlett_master.exe).

Start it
--------
Windows: double-click PlayVice.exe. Windows may warn that it does not know the program ("More info", then
         "Run anyway"). The layers need Microsoft's Visual C++ Redistributable (x64); most gaming PCs have
         it, and PlayVice says so when it is missing: https://aka.ms/vc14/vc_redist.x64.exe
Linux:   double-click PlayVice (or run ./PlayVice). It needs Steam with Proton Experimental installed
         (Steam, Library, Tools, "Proton Experimental") and a Linux from 2022 or later (glibc 2.35:
         Ubuntu 22.04, Mint 21, Fedora 36, Debian 12 or newer, or Arch).

The first time, press GAME FOLDER and pick the folder of your game. Then press Play.
PlayVice sees your system and graphics card (NVIDIA or AMD) by itself and starts larp the way its own
scripts do.

PlayVice.exe needs nothing beside it. Started alone (from the desktop or a downloads folder) it keeps what
it builds and your saves in a folder of your own: %LOCALAPPDATA%\PlayVice on Windows,
~/.local/share/PlayVice on Linux (Settings, About opens it).

The window
----------
Play      the deck: the build you picked is the cassette in it. PLAY starts it (a click on the cassette does
          too), STOP ends it, and the needle shows the frame rate. Beside it the quick settings (console,
          upscaler, frame generation, frame cap, Reflex, first person, FPS counter); under it your other tapes:
          click one to put it in the deck.
Library   every card, with Play and Uninstall, the installs you already had, and the box for a fork of your own.
Settings  larp's own settings (the ones of its F10 menu) as a page, the game folder, the controller's
          button icons, this PC's cores and threads, your saves, and PlayVice's version.
The graphics settings are locked while a game runs: use F10 in the game then.

Frame rate: while a game runs, the bottom of the window shows the frame rate as the layer itself counts it.
Settings, This PC shows what the last session came to. "FPS counter" shows the layer's own counter in the
game (F9 switches it there). "Check this PC" lists what a start needs and what was found.
The window moves (Settings, About, Motion switches that off); it stands still while you play.

Tapes that are still in their wrapper
-------------------------------------
"DOWNLOADS ON FIRST PLAY" (Vodka Continued, VIctory Suspect, WingVIn): Play downloads the release its makers
published, checks that it is that file to the byte, and starts it. No build tools are needed. When
Microsoft's Visual C++ runtime is not on the PC, Play installs it first with Microsoft's own installer: click
Yes when Windows asks.
A card that says "BUILDS ON FIRST PLAY" is one whose program is not on this PC yet. Press Play and
PlayVice downloads larp's source and builds it on your PC, once (a whole build, so it takes a while), then
starts it. The scripts that do it are inside PlayVice. The build needs Git, Rust and, on Windows, Visual
Studio's C++ Build Tools: when one is missing on Windows, Play says which and INSTALL AND PLAY gets them with
winget, Windows' own installer, and then builds. Click Yes when Windows asks for permission. Settings, Game,
BUILD TOOLS shows which are there. If a build stops, do what it names and press Play again: it carries on
where it was.

Uninstall (Library) deletes a card's program and what its build left behind, so that the next Play builds
it again from nothing. Your saves and settings stay.

While you play
--------------
PlayVice's window closes a few seconds after the game starts and opens again when the game ends. To keep
it open (Stop, the log, the frame rate): Settings, About, WHILE YOU PLAY. Closing the game's window
(Alt+F4) ends the game; PlayVice notices and comes back. Only one PlayVice runs at a time: starting it
again brings the window you have to the front. The upscaler, frame generation, Reflex and frame rate
PlayVice picks for a new card can be changed in the game's own menu.

Saves
-----
PlayVice keeps one save for you: the one on this PC with the biggest save number, and of equal numbers the
largest saves folder. Settings, Saves shows it: its name, its save number, the size of its folder, when you last played and on which card. Whatever card you press Play on starts with it, and what
that card had before goes to its save-backups folder first, so nothing is lost.

Import brings a save in from a folder (an export, a backup, another PlayVice, LarpCity or Leila install),
Leila file takes the leila-saves.zip that Leila's launcher exports (Settings, "Share and back up"), and
Export copies the chosen card's saves and settings into a folder you pick. The other saves on the PC (what
the other cards have, and the backups) are under "Older saves and backups": press SHOW to see them and COPY
HERE to go back to one.

PlayVice also copies your saves to a folder outside its own, at every start and after every game when they
changed: Documents\PlayVice saves on Windows, ~/.local/share/playvice-saves on Linux (Settings, Saves, SAFE
COPIES opens it). It keeps the newest five of each card and always the furthest one. When PlayVice's folder is
gone, a new PlayVice takes your furthest save from there at its first Play.

"Your save comes along" has three settings. ALWAYS (the default): every card starts with your furthest
save. ASK: Play asks first. NEVER: every card keeps to its own. A backup or a copy never takes a save's
place without asking. The furthest save is the one with the biggest save number, and of
equal numbers the one with the largest saves folder; a folder that is clearly smaller (a game begun again)
never counts as further. PlayVice
looks in its own builds, in another PlayVice folder on this PC (an older one), in your LarpCity and Leila
installs, in the save-backups folders and in a copy you put in PlayVice's data folder. A new
build also gets a copy of the pipelines of the build you played before it, so less is compiled again; that
copy can be 5 to 20 GB and is skipped when the drive has no room for it.

Updates
-------
When this PlayVice has an update address (Settings, About shows it), each start looks there for a newer
PlayVice, fetches it and checks it; it runs from the next start. Without one it stays as it is.

New releases of LarpCity
------------------------
Each start asks larp's own site (git.larpcity.xyz/larpcity/larp) and its GitHub repository
(github.com/larpcity/larp) for its release tags. A release or release
candidate that came after the cards PlayVice has gets a card of its own in the Library, marked NEW FROM
LARP, for your card's build (NVIDIA, AMD or Linux). It is built from its source on its first Play, like the
others, and starts with a copy of your newest saves and settings. The cards you had stay. It needs Git on
the PC; Settings, About says what the last look found.
Such a release is built the way the newest one PlayVice knows is built. If larp's makers change how it is
built, that build stops and says what it could not do, and a newer PlayVice is needed for it.

Which drive it uses
-------------------
Everything PlayVice writes is on the drive PlayVice's folder is on, on Windows and Linux. Put that folder on
the drive you want and nothing is built or kept on the system drive.
- PlayVice's folder: the game programs it built, your saves and settings, the caches and the logs. It is
  beside PlayVice.exe when you unpacked the zip, else %LOCALAPPDATA%\PlayVice (Linux: ~/.local/share/PlayVice).
  Settings, Game, STORAGE, MOVE takes all of it to a folder you pick (PlayVice makes a folder PlayVice in it)
  and starts PlayVice again there. Nothing is lost; on another drive the files are copied, compared, and
  only then removed from the old place. USUAL moves them back. A one-line file root.txt stays in the first
  place: it names the new one. On Linux the folder has to be on a Linux drive (ext4, btrfs, xfs).
- The download folder: building a card downloads its source and compiles it, about 20 GB on Windows (25 on
  Linux) with everything built. When PlayVice's folder is on the system drive this is
  %LOCALAPPDATA%\play-build (Linux: ~/.cache/play-build); on any other drive it is play-build in PlayVice's
  folder, and it moves with it. On Windows the Rust compiler a build needs, the packages it fetches and its
  temporary files go there as well. CHANGE picks another folder (a folder play-build in it).
- Old downloads: when earlier builds left a play-build folder on the system drive that nothing uses any
  more, STORAGE shows it with its size and DELETE. No game, save or setting is in it.
What PlayVice cannot place: Git, rustup itself and Visual Studio's Build Tools, which their own installers
put on the system drive, and what earlier builds left in your user folder (.rustup, .cargo\registry).

NVIDIA on Windows: the shader heap
----------------------------------
NVIDIA's driver gives a program little room for its shaders, and the game can crash after the loading screen
because of it (0x887A0005). Settings, Game, NVIDIA, SET changes that for the chosen card, once; click Yes when
Windows asks for permission. LarpCity's own F10 menu can do the same (Memory).

Shaders
-------
Settings, Game, SHADERS shows how much each card compiled and CLEAR deletes it: for the space, or when the
picture is broken after an update. The next start of that card makes them again (10 to 30 minutes). Saves and
settings stay.

Something does not work
-----------------------
COPY LOG (bottom right) copies one text: PlayVice's version, your PC, the chosen card and the newest log, with
your user name taken out. Paste it where you ask for help. LOGS opens the folder with all of them.

A game you already have (Windows)
---------------------------------
LarpCity or Leila that is on this PC already does not have to be built or set up again. PlayVice plays it
where it stands: its program, its compiled pipelines, its saves and its settings stay in its own folder and
nothing is copied. Its own launcher or scripts keep working beside PlayVice.
- LarpCity: PlayVice looks for it at every start (the first folders of each drive, Games, your desktop,
  downloads and documents) and puts it in the Library by itself. Somewhere else? Library, ADD A GAME YOU
  ALREADY HAVE, and pick its folder (the one with bin\larp.exe in it). It
  gets two cards, "LarpCity, your install". REMOVE on a card takes it out of PlayVice's list again; the folder
  is not touched.
- Leila with its own launcher is found by itself (in %LOCALAPPDATA%\Leila, or where its launcher put it; or
  add its folder the same way). The Leila cards then use it: see Leila below.
When PlayVice has no game folder yet it takes the one that install was last started with.

Settings for your PC
--------------------
Settings, Graphics, FOR THIS PC: SHOW asks the build what it recommends for your graphics card (LarpCity
keeps a table of what players report works best on 6, 8, 12 and 16 GB cards) and shows how that differs
from what is set now. Nothing changes until you press APPLY. LarpCity 1.3.1 and later.
Settings, This PC, MEASURE (Linux): starts the game without a window on your save, stands still, and
tells the frame rate, how busy the card was and how much of its memory was in use. The same scene every
time, so you can compare two builds or a setting before and after.

More forks, and how it looks
----------------------------
ADD A FORK OF YOUR OWN takes any other fork's address: it gets a card and
is built on its first Play.
Settings, About, LOOK: four sets of colours, the size everything is drawn at, and motion on or off.

Vodka Continued
---------------
Vodka's makers stopped, and Vodka Continued goes on from it. PlayVice starts it the way a LarpCity card starts,
without its own launcher, with saves and settings of its own: your furthest save comes along, as for every
card. It is made for Windows and NVIDIA or AMD cards; on Linux it runs under Proton. Its own launcher has a
second, newer renderer ("Native"); PlayVice uses the one that is called Legacy there.
Do you still have the old Vodka? Its card stays for as long as its program is on your PC. It has no Uninstall,
because nothing can build it again.

VIctory Suspect
---------------
For NVIDIA cards. Release 3.3.1 comes with two engines; PlayVice starts Suspect Classic.

WingVIn and PengVIn (AMD Radeon RX 6000, 7000 and 9000)
-------------------------------------------------------
PengVIn is for Linux, and WingVIn is its port to Windows. They open a window of their own, and their settings
are in there. PlayVice gets them, gives them your game folder and starts them. WingVIn keeps its saves and
settings beside its program (data\wingvin) and updates itself. They do not run on NVIDIA cards.

A newer Vodka Continued or VIctory Suspect: PlayVice looks at every start. When one is out, Play on the card asks
whether you want it. When getting it fails, the one you have stays.

Leila
-----
The cards "Leila ..., Series S" and "Series X" start Leila without Leila's launcher, the way a LarpCity card
starts. Resolution, DLSS or FSR, frame generation and the frame cap are set in the game's own menu (F10), not
in Leila's launcher.
- Leila is installed on this PC already (Windows): Play starts it at once, with the pipelines, saves and
  settings it has. Nothing is built.
- It is not: the first Play builds it from Leila's source (a while, once). On Windows that needs Git, Rust,
  Visual Studio's C++ Build Tools and Python 3; Play offers to install what is missing.
- A new release of Leila or LarpCity: PlayVice finds it at a start. A new stable release is your choice: Play
  asks once, says what can go wrong, and you pick UPDATE, NOT NOW or SKIP THIS RELEASE. Leila's is then built on
  that Play; your pipelines, saves and settings stay, and when the build fails you keep playing the Leila you had.
  LarpCity's gets a card of its own and the card you had stays.

A fork of your own: in the Library, paste its address (https://...) in ADD A FORK OF YOUR OWN and press ADD. It gets a
card there and is built on its first Play. It has to be built like a VIctory fork. On Linux its
build runs in a closed box: the fork's code sees its own folder and the compilers, not your home folder,
and has no network while it compiles. Windows has no such box.

Cores and threads (THIS PC)
---------------------------
Settings, This PC shows the processor, memory and card PlayVice found. On AUTOMATIC it fits a
start to them: a game gets every processor thread, a build takes every thread but two (and no more than
one for every 3 GB of memory). LarpCity's stream budget is its own, unless cnf_stream_budget in data/play.cfg
names one. On BY HAND you set how many cores a game gets, with every thread of each core or one, and
how many threads a build takes. On Linux a game then sees only those processors; on Windows it is held to
them. Whether fewer threads make the game faster or slower has not been measured.

What a first start does
-----------------------
- larp translates and compiles the game's shaders on its first start, with a progress bar at the top: larp
  says 10 to 30 minutes, longer on older processors. It is not stuck. Later starts are quick.

Linux notes
-----------
- With bubblewrap installed, each game runs in a closed sandbox: no network, and no view of your home
  folder except the game folder and this one. Untick "Closed sandbox" to run without it.
- With gamescope installed, the game gets its own full-screen window (1920x1080).
- Each card gets its own Proton prefix in data/<card>/prefix.

Where things are
----------------
(in PlayVice's folder: beside the program, or the folder of your own named above)
layers/<card>/   each card's program
data/<card>/     saves, caches and settings of each card
scripts/         the build scripts, written by PlayVice when it runs alone
data/logs/       one log per start (the "Logs" button)
data/own-forks.txt   the forks you added yourself
SOURCES.txt      where each program comes from; licences/ the licences
