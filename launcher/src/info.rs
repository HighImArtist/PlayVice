//! What the window says about each fork: the build, how fast it runs and what it needs. Figures are the fork's own
//! (from its README or release notes, on its author's PC); each line names its PC.

pub struct Info {
    pub build: &'static [&'static str],
    pub performance: &'static [&'static str],
    pub needs: &'static [&'static str],
}

pub fn of(id: &str) -> Option<&'static Info> {
    Some(match id {
        "cnf-larpcity-s" | "cnf-larpcity-x" => &Info {
            build: &[
                "LarpCity 1.4.3 (31 Dec 2026, git.larpcity.xyz/larpcity/larp): larp itself, which the other forks come from. It is the package its makers publish for your card, unchanged, downloaded from them and checked against its SHA-256. Nothing is compiled.",
                "PlayVice starts the program itself, without its launcher window, so the quick settings, the settings page, mods, saves and Uninstall work for it. DLSS, FidelityFX, XeSS and SDL3 come with the package.",
                "Everything it writes is its own, in data/cnf-larpcity. Its first Play copies the saves and settings of an older LarpCity in PlayVice, once; otherwise a build without a save starts with the furthest save on this PC.",
                "The first start translates every shader, once; that takes a while. The card follows its releases: Play asks once whether you want a new one.",
            ],
            performance: &[
                "Not played with PlayVice yet. The release before it, 1.3.1, was played for many hours on Linux under Proton with an NVIDIA card.",
            ],
            needs: &[
                "Windows 10 or 11, or Linux with Proton Experimental or GE-Proton 11-16 or newer.",
                "A processor with AVX2. On Windows its makers have a package each for NVIDIA, AMD and Intel Arc cards, and PlayVice takes the one for yours.",
                "Series S: for cards with 6 to 12 GB of video memory; Series X: 16 GB or more.",
            ],
        },
        "leila-s" | "leila-x" => &Info {
            build: &[
                "Leila 2.5.1 (tshadofr, 31 Dec 2026, github.com/tshadofr/Leila): larp renamed, with Leila's own patches. Her maker publishes one program, the launcher with the engine inside. PlayVice downloads it, checks it against its SHA-256 and takes the engine out, unchanged. Nothing is compiled.",
                "Leila's own launcher window is not used. PlayVice starts the engine as it starts a LarpCity card, so the quick settings, the settings page, saves and Uninstall work for it. What only her launcher sets, such as its tuning for each card and its XeSS and MFG-Unlocker downloads, is not in here.",
                "Everything it writes is its own, in data/leila. Saves of another card come over in Settings, Saves.",
                "The first start translates every shader, once; that takes a while. The card follows its releases: Play asks once whether you want a new one.",
            ],
            performance: &[
                "Leila 2.1.0 was played on Linux under Proton with an NVIDIA card (11 Dec 2026). 2.5.1 was not played with PlayVice yet.",
            ],
            needs: &[
                "Windows 10 or 11, or Linux with Proton Experimental or GE-Proton 11-16 or newer. Her maker makes it for Windows.",
                "About 300 MB to download, and NVIDIA's Streamline kit once (276 MB).",
                "Series S: for cards with 6 to 12 GB of video memory; Series X: 16 GB or more.",
            ],
        },
        "cnf-vodkac-s" | "cnf-vodkac-x" => &Info {
            build: &[
                "Vodka Continued 1.1.5 (30 Dec 2026, git.gtahub.st/ClemEsBot1/vodka-continued): Vodka, a fork of larp, kept going by the community after its maker stopped. It is the program its makers publish, unchanged, downloaded from them and checked against its SHA-256. Nothing is compiled.",
                "PlayVice starts the program itself, without its launcher window, so the quick settings, the settings page, mods, saves and Uninstall work for it. NVIDIA's Streamline and DLSS, AMD's FidelityFX and, on Windows, SDL3 for PlayStation controllers are put beside it. Its launcher also offers MFG-Unlocker, XeSS and a second renderer, Native: those are not started here.",
                "Everything it writes is its own, in data/cnf-vodkac. A build without a save starts with the furthest save on this PC, so a Vodka save comes along by itself.",
                "The first start translates every shader, once; that takes a while. The card follows its releases: Play asks once whether you want a new one.",
                "Its official place is GTA Hub (git.gtahub.st). Any other site with its name is a fake; one of them spreads a password stealer.",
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
        "cnf-vodka092-s" | "cnf-vodka092-x" => &Info {
            build: &[
                "Vodka 0.9.2 (23 Dec 2026), the last one of its own makers: a fork of larp for Windows and NVIDIA cards, unchanged. Its first address is offline, but its source is in Vodka Continued's repository. It is built on your PC from that source, at the exact commit of the release, the way its own release script builds it.",
                "Vodka Continued goes on from it, and has a card of its own. This one stays at 0.9.2.",
                "PlayVice starts the program itself, without Vodka's launcher window, so the quick settings, the settings page, mods, saves and Uninstall work for it. NVIDIA's Streamline and DLSS, AMD's FidelityFX and, on Windows, SDL3 for PlayStation controllers are put beside it. MFG-Unlocker and XeSS are not.",
                "Everything it writes is its own, in data/cnf-vodka092. A build without a save starts with the furthest save on this PC.",
            ],
            performance: &[
                "Not measured here yet. New in it since 0.9.0: steadier frame pacing, faster texture streaming while driving, optional sharper reflections, and a PlayStation controller over Bluetooth with its triggers and speaker.",
            ],
            needs: &[
                "An NVIDIA GeForce RTX card and a processor with AVX2.",
                "Built from source on its first Play. That takes an hour or more, about 25 GB of free disk, and Git, Rust and, on Windows, Visual Studio's C++ Build Tools, which PlayVice offers to install there. Want to play right away? Vodka Continued only has to be downloaded.",
                "Series S: for cards with 6 to 12 GB of video memory; Series X: 16 GB or more.",
            ],
        },
        "cnf-vodka-s" | "cnf-vodka-x" => &Info {
            build: &[
                "Vodka 0.9.0 (22 Dec 2026), two releases before the last of its own makers: a fork of larp for Windows and NVIDIA cards, unchanged. Its first address is offline, but its source is in Vodka Continued's repository. It is built on your PC from that source, at the exact commit of the release, the way its own release script builds it.",
                "Vodka Continued goes on from it, and has a card of its own. Vodka 0.9.2 has one too. This one stays at 0.9.0, for who likes it as it is.",
                "PlayVice starts the program itself, without Vodka's launcher window, so the quick settings, the settings page, mods, saves and Uninstall work for it. NVIDIA's Streamline and DLSS, AMD's FidelityFX and, on Windows, SDL3 for PlayStation controllers are put beside it. MFG-Unlocker and XeSS are not.",
                "Everything it writes is its own, in data/cnf-vodka. A build without a save starts with the furthest save on this PC.",
            ],
            performance: &[
                "Played on Linux under Proton with an RTX 5060 Ti. Version 0.6.3 gave about 34 frames a second in the city there without frame generation (12 Dec 2026).",
                "Not tried on Windows with PlayVice.",
            ],
            needs: &[
                "An NVIDIA GeForce RTX card and a processor with AVX2.",
                "Built from source on its first Play. That takes an hour or more, about 25 GB of free disk, and Git, Rust and, on Windows, Visual Studio's C++ Build Tools, which PlayVice offers to install there. Want to play right away? Vodka Continued only has to be downloaded.",
                "Series S: for cards with 6 to 12 GB of video memory; Series X: 16 GB or more.",
            ],
        },
        _ => return None,
    })
}
