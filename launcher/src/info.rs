//! What the window says about each fork: the build, how fast it runs and what it needs. Figures are the fork's own
//! (from its README or release notes, on its author's PC); each line names its PC.

pub struct Info {
    pub build: &'static [&'static str],
    pub performance: &'static [&'static str],
    pub needs: &'static [&'static str],
}

pub fn of(id: &str) -> Option<&'static Info> {
    Some(match id {
        "cnf-rc-s" | "cnf-rc-x" => &Info {
            build: &[
                "larp v1.3.1-linux-rc.4 (LarpCity, 10 Dec 2026), its build for Linux under Proton, unchanged: the files of its official package (git.larpcity.xyz/larpcity/larp/releases), checked against the checksums the release lists. Not built here.",
                "Among what is new against v1.3.0 (the release candidates' notes): fixes for blocky tiled sun shadows and, on NVIDIA cards, for black flickering objects; FSR frame generation takes over when DLSS frame generation is refused; a faster first load; new experimental rows in F10 (vignette, film grain, lens flares, field of view, HDR), an experimental weather fix that is off by default, and \"Recommend settings for my PC\".",
                "Everything it writes is its own, in data/cnf-rc. Its first Play copies the saves, settings and shader caches of the 1.3.0 card into it, once; from then on the two do not meet.",
                "The first start translates every shader again, once, and rebuilds the pipelines whose shaders changed (larp: 711 of 1,110 on NVIDIA cards, 6 on others). Later starts are quick.",
                "Each start's output is kept in data/cnf-rc/logs/play-<card>-<time>.log: the file its makers ask for in reports (their play.log).",
            ],
            performance: &[
                "Played for many hours on Linux under Proton with an NVIDIA card (December 2026): it runs smoothly there.",
            ],
            needs: &[
                "Linux with Proton Experimental or GE-Proton 11-16 or newer.",
                "A download, not built by the installers: the cards show only in a package that has layers/cnf-rc.",
                "Series S: for cards with 6 to 12 GB of video memory; Series X: 16 GB or more.",
            ],
        },
        "cnf-131-s" | "cnf-131-x" => &Info {
            build: &[
                "larp v1.3.1 release candidate 4 (LarpCity, 10 Dec 2026) for Windows, unchanged: built on your PC from larp's source at the commit its tag for your card names (v1.3.1-rc.4 for NVIDIA, v1.3.1-amd-rc.4 for AMD), with its replacement shaders. DLSS and FidelityFX come from NVIDIA and AMD. A release candidate is a test build.",
                "Among what is new against v1.3.0 (the release candidates' notes): fixes for blocky tiled sun shadows and, on NVIDIA cards, for black flickering objects; FSR frame generation takes over when DLSS frame generation is refused; a faster first load; new experimental rows in F10.",
                "Everything it writes is its own, in data\\cnf-131. A build without a save starts with the furthest save on this PC. Settings, Saves brings saves over again later.",
                "The first start translates every shader again, once; larp says 10 to 30 minutes. Later starts are quick.",
                "larp's README asks NVIDIA owners, once, in an administrator PowerShell in layers\\cnf-131\\bin: .\\larp.exe nv-profile --mb 2048.",
            ],
            performance: &["Not played here: this card is built and run on Windows only."],
            needs: &[
                "Windows 10 or 11.",
                "Built from source on its first Play (a whole build of larp: it takes a while and needs Git, Rust and Visual Studio's C++ Build Tools, which PlayVice offers to install).",
                "Series S: for cards with 6 to 12 GB of video memory; Series X: 16 GB or more.",
            ],
        },
        "leila-s" | "leila-x" => &Info {
            build: &[
                "Leila 2.1.0 (\"Leila Winter\", tshadofr, 10 Dec 2026): its engine, built on your PC the way Leila's own build script makes it. The source is larp at the commit Leila names (v1.3.0 and 26 commits of larp's Windows line), renamed, with Leila's 41 patches: its pipeline and shader-cache work, its F1 and F4 menus, its fixes for AMD cards, a DLSS model for each quality mode.",
                "Leila's own launcher window is not built. PlayVice starts the engine as it starts a LarpCity card, so the quick settings, the settings page, saves and Uninstall work for it.",
                "It is larp's Windows line: larp's own work for Linux under Proton (its v1.3.0 Linux release and the 1.3.1 release candidates) is not in it. Here it runs under Proton as a Windows program.",
                "Everything it writes is its own, in data/leila. Saves of another card come over in Settings, Saves.",
                "The first start translates every shader, once; that takes a while. Each start's output is kept in data/leila/logs/play-<card>-<time>.log.",
            ],
            performance: &[
                "Played on Linux under Proton with an NVIDIA card (11 Dec 2026): it starts and plays there. A first session makes its pipelines while you play.",
            ],
            needs: &[
                "Windows 10 or 11, or Linux with Proton Experimental or GE-Proton 11-16 or newer.",
                "Built from source on its first Play (a whole build of larp: it takes a while and needs git, python3, clang and Rust).",
                "Series S: for cards with 6 to 12 GB of video memory; Series X: 16 GB or more.",
            ],
        },
        "cnf-vodkac-s" | "cnf-vodkac-x" => &Info {
            build: &[
                "Vodka Continued 1.1.5 (30 Dec 2026, git.gtahub.st/ClemEsBot1/vodka-continued): Vodka, a fork of larp, kept going by the community after its maker stopped. It is the program its makers publish, unchanged, downloaded from them and checked against its SHA-256. Nothing is compiled.",
                "PlayVice starts the program itself, without its launcher window, so the quick settings, the settings page, mods, saves and Uninstall work for it. NVIDIA's Streamline and DLSS, AMD's FidelityFX and, on Windows, SDL3 for PlayStation controllers are put beside it. Its launcher also offers MFG-Unlocker, XeSS and a second renderer, Native: those are not started here.",
                "Everything it writes is its own, in data/cnf-vodkac. A build without a save starts with the furthest save on this PC, so a Vodka save comes along by itself.",
                "The first start translates every shader, once; that takes a while. The card follows its releases: Play asks once whether you want a new one.",
                "Its makers name two official places, GTA Hub and CodeFloe. Any other site with its name is a fake; one of them spreads a password stealer.",
            ],
            performance: &[
                "Its makers, on an RTX 4070 SUPER at 1440p with DLSS Quality and without frame generation: 42 frames a second on average over their test routes.",
                "Not played with PlayVice yet.",
            ],
            needs: &[
                "A processor with AVX2. Its makers test on an NVIDIA RTX card; AMD cards work too, with fewer tests.",
                "Windows 10 or 11, or Linux with Proton.",
                "Series S: for cards with 6 to 12 GB of video memory; Series X: 16 GB or more.",
            ],
        },
        "cnf-suspect-s" | "cnf-suspect-x" => &Info {
            build: &[
                "VIctory Suspect 3.3.1 (1 Jan 2027, github.com/DKSus17/Suspect; its makers call it Suspect now): its engine Suspect Classic 3.2.1, a fork of larp by way of larp-more-better. It is the package its makers publish, unchanged, checked against its SHA-256. Nothing is compiled.",
                "PlayVice starts the engine itself, without its launcher window, so the quick settings, the settings page, mods, saves and Uninstall work for it. DLSS, Ray Reconstruction, Streamline, FidelityFX and XeSS come with the package. Its second engine, Suspect Native, is not in here.",
                "Everything it writes is its own, in data/cnf-suspect. A build without a save starts with the furthest save on this PC.",
                "The first start prepares the shaders and can take half an hour or more, its makers say. The card follows its releases: Play asks once whether you want a new one.",
            ],
            performance: &["Not played with PlayVice yet. Its makers test on an RTX 3070."],
            needs: &[
                "An NVIDIA card: GTX 16, RTX 20 or newer. Suspect Classic does not run on AMD or Intel cards.",
                "A processor with AVX2. About 400 MB to download and 10 GB for its shaders.",
                "Windows 10 or 11. On Linux it runs under Proton as a Windows program; its makers do not test that.",
            ],
        },
        "wingvin" => &Info {
            build: &[
                "WingVIn 0.1.22 (31 Dec 2026, git.gtahub.st/wingvindev/WingVIn): PengVIn for Windows. PengVIn's own makers make no Windows version; WingVIn is the port by makers of its own. It is the program they publish, unchanged, checked against its SHA-256.",
                "It is not a larp fork: a renderer of its own on Vulkan, with its own graphics driver beside it. Play opens its own window; press Play there. PlayVice has told it your game folder. Its settings, mods and updates are in that window, not in PlayVice's Settings.",
                "Everything it has is in data\\wingvin\\app: the program, its settings, saves and shaders. Uninstall leaves that folder alone. Saves of the other builds do not come over.",
            ],
            performance: &["Not tried here: it needs a Radeon card. Its makers played it on an RX 7800 XT and an RX 9070 XT."],
            needs: &[
                "A Radeon RX 6000, 7000 or 9000 with a recent Adrenalin driver. It does not start on NVIDIA cards.",
                "Resizable BAR (Smart Access Memory) on in the BIOS, and a processor with AVX2.",
                "Windows 10 22H2 or 11, 32 GB of memory (16 GB works, slower) and about 10 GB of disk space.",
            ],
        },
        "pengvin" => &Info {
            build: &[
                "PengVIn 0.3.3 (source of 31 Dec 2026, on Radicle): a Linux program of its own, not a larp fork and without Proton. It is built on your PC from its source, unchanged.",
                "Play opens its own window. The first time it sets up its graphics driver and upscalers there, which needs the network and compilers. Its settings, mods and saves are in that window, not in PlayVice's Settings.",
                "Everything it writes is in data/pengvin. Saves of the other builds do not come over. It runs outside PlayVice's closed sandbox, because its own setup needs the network and your compilers.",
            ],
            performance: &["Not tried here: it needs a Radeon card."],
            needs: &[
                "Linux and a Radeon RX 6000, 7000 or 9000, and a processor with AVX2.",
                "Not on NVIDIA: its makers only have that in test versions, and warned that it can freeze the whole PC. PlayVice does not start it on such a card.",
                "To build it: a C compiler, glslang and Rust.",
            ],
        },
        "cnf-vodka-s" | "cnf-vodka-x" => &Info {
            build: &[
                "Vodka, a fork of larp for Windows and NVIDIA cards, as it was built on your PC. Its makers stopped and its source is offline, so PlayVice cannot build it again: this card shows only where it is already, and has no Uninstall.",
                "Vodka Continued goes on from it. Its card takes your newest save along on its first start; this one stays as it is.",
                "Everything it writes is its own, in data/cnf-vodka.",
            ],
            performance: &[
                "On Linux under Proton with an RTX 5060 Ti (12 Dec 2026, version 0.6.3): about 34 frames a second in the city without frame generation.",
            ],
            needs: &[
                "An NVIDIA GeForce RTX card and a processor with AVX2.",
                "Series S: for cards with 6 to 12 GB of video memory; Series X: 16 GB or more.",
            ],
        },
        _ => return None,
    })
}
