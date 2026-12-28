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
                "larp v1.3.1 release candidate 4 (LarpCity, 10 Dec 2026) for Windows, unchanged: built on your PC from larp's source at the commit its tag for your card names (v1.3.1-rc.4 for NVIDIA, v1.3.1-amd-rc.4 for AMD), with its replacement shaders. DLSS and FidelityFX come from NVIDIA and AMD. A release candidate is a test build: the 1.3.0 card stays as it is beside it.",
                "Among what is new against v1.3.0 (the release candidates' notes): fixes for blocky tiled sun shadows and, on NVIDIA cards, for black flickering objects; FSR frame generation takes over when DLSS frame generation is refused; a faster first load; new experimental rows in F10.",
                "Everything it writes is its own, in data\\cnf-131. Its first Play copies the saves and settings of the 1.3.0 card into it, once; from then on the two do not meet. Settings, Saves brings saves over again later.",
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
                "Linux with Proton Experimental or GE-Proton 11-16 or newer. On Windows, use Leila's own leila.exe (github.com/tshadofr/Leila).",
                "Built from source on its first Play (a whole build of larp: it takes a while and needs git, python3, clang and Rust).",
                "Series S: for cards with 6 to 12 GB of video memory; Series X: 16 GB or more.",
            ],
        },
        "cnf-vodka-s" | "cnf-vodka-x" => &Info {
            build: &[
                "Vodka v0.6.3 (skuza, 12 Dec 2026, github.com/skuza-oss/vodka), a fork of larp for Windows and NVIDIA cards, unchanged: its program, built on your PC from its source at the commit of that release, the way its own release script builds it, with its replacement shaders. DLSS and FidelityFX come from NVIDIA and AMD.",
                "Vodka's own launcher window is not built. PlayVice starts the program as it starts a LarpCity card, so the quick settings, the settings page, saves and Uninstall work for it. NVIDIA's Streamline, which Vodka's DLSS frame generation goes through, is beside it, and on Windows SDL3 for PlayStation controllers too (on Linux they reach Vodka without it). What else Vodka's launcher downloads on request is not here: MFG-Unlocker and XeSS.",
                "Everything it writes is its own, in data/cnf-vodka. A build without a save starts with the furthest save on this PC; Settings, Saves brings one over later.",
                "The first start translates every shader, once; that takes a while. On Linux each start's output is kept in data/cnf-vodka/logs/play-<card>-<time>.log.",
                "The card follows Vodka's releases: a start looks for one after the Vodka that is here, Play asks once whether you want it, and after a yes it is built and takes the old one's place. A build that fails keeps the Vodka you have.",
            ],
            performance: &[
                "On Linux under Proton with an RTX 5060 Ti (12 Dec 2026), in starts without a window that loaded the same save: about 34 frames a second in the city without frame generation, where LarpCity 1.3.1 gave about 29 to 31.",
                "DLSS frame generation at 3x: Streamline reported three frames shown for each of the game's. Under Proton it also writes one error line a frame into the log (about 30 MB an hour); the game goes on.",
                "Not played by hand with this build yet, and not tried on Windows.",
            ],
            needs: &[
                "An NVIDIA GeForce RTX card and a processor with AVX2: Vodka is built and tested by its maker on NVIDIA only.",
                "Windows 10 or 11, which is what Vodka is made for. On Linux it runs under Proton as a Windows program; its maker does not support that.",
                "Built from source on its first Play (a whole build of larp: it takes a while and needs Git, Rust and, on Windows, Visual Studio's C++ Build Tools, which PlayVice offers to install there).",
                "Series S: for cards with 6 to 12 GB of video memory; Series X: 16 GB or more.",
            ],
        },
        "cnf-sniff-s" | "cnf-sniff-x" => &Info {
            build: &[
                "Sniff is PlayVice's own test build: LarpCity v1.3.1's source for Linux / Proton, unchanged, built on your PC with other build settings than LarpCity's own (fat link-time optimisation and one codegen unit, as Vodka's maker builds Vodka).",
                "It is a LarpCity card in everything else: the quick settings, the settings page, saves and Uninstall work for it. DLSS and FidelityFX come from NVIDIA and AMD.",
                "Everything it writes is its own, in data/cnf-sniff. Its first start copies the saves, settings and pipelines of your newest LarpCity card, so it does not compile them again.",
                "Experimental: it changes when a setting or a change measures faster on PlayVice's test scene, and what does not is taken out again.",
            ],
            performance: &[
                "Measured on Linux under Proton with an NVIDIA card (12 Dec 2026), on one scene in the city, standing still, without frame generation; see the README for the numbers. Not played yet.",
            ],
            needs: &[
                "Linux with Proton Experimental or GE-Proton 11-16 or newer, and a processor with AVX2. Not on Windows yet.",
                "Built from source on its first Play (a whole build of larp with heavier settings: it takes longer than a LarpCity card and needs git, python3, clang and Rust).",
                "Series S: for cards with 6 to 12 GB of video memory; Series X: 16 GB or more.",
            ],
        },
        "cnf-130-s" | "cnf-130-x" => &Info {
            build: &[
                "larp v1.3.0 (LarpCity, 9 Dec 2026), its release for Windows NVIDIA, Windows AMD and Linux under Proton, unchanged: built on your PC from larp's source at the commit its package for your system and card names, with its replacement shaders. DLSS and FidelityFX come from NVIDIA and AMD.",
                "New against v1.2.x (its release notes): shader cache keys that let a later update re-translate only the shaders it changes, a fix for a crash after about 30 minutes of play, a fix for frame-generation flicker on a driven car, archives read about 4 times faster, less processor work when a frame is sent to the card, and a play.log that starts with the system it ran on.",
                "Everything it writes is its own, in data/cnf-130. To go on with an earlier save, copy the saves and storage folders of another larp install into data\\cnf-130\\data\\7952987A.",
                "The first start translates every shader again, once (the cache keys changed), and rebuilds the pipelines whose shaders changed; larp says 10 to 30 minutes. Later starts are quick.",
                "On Linux Settings, Game has larp's opt-in \"Textures in lasting heaps\", off unless chosen, and each start's output is kept in data/cnf-130/logs/play-<card>-<time>.log.",
                "On Windows larp's README asks NVIDIA owners, once, in an administrator PowerShell in layers\\cnf-130\\bin: .\\larp.exe nv-profile --mb 2048.",
            ],
            performance: &[
                "Played for many hours on Linux under Proton with an NVIDIA card (December 2026): it runs smoothly there.",
            ],
            needs: &[
                "Linux with Proton Experimental or GE-Proton 11-16 or newer (a processor with AVX2), or Windows 10 or 11.",
                "Built from source on its first Play (a whole build of larp: it takes a while and needs Git, Rust and, on Windows, Visual Studio's C++ Build Tools, which PlayVice offers to install there).",
                "Series S: for cards with 6 to 12 GB of video memory; Series X: 16 GB or more.",
            ],
        },
        _ => return None,
    })
}
