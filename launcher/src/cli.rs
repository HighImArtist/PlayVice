//! What PlayVice does when it is started with a command instead of a window.
use super::*;

/// `PlayVice --print <layer>`: what a start would run, without running it (and without the window).
pub(super) fn print_plan(id: &str) -> Result<(), String> {
    let app = App::new();
    let game_dir = game_folder(Path::new(app.game_text.trim())).ok_or("no game folder set (data/play.cfg game_dir=...)")?;
    let ctx = app.ctx(game_dir);
    println!(
        "system: {:?}, card: {} ({:?}), proton: {:?}",
        ctx.os,
        ctx.gpu.name,
        ctx.gpu.vendor,
        ctx.proton.as_ref().map(|p| &p.dir)
    );
    println!("sandbox: {}, gamescope: {}, repository: {:?}", ctx.sandbox, ctx.gamescope, ctx.source);
    println!("{}", app.pc_line());
    println!("fit: {}", if app.fit.auto { "automatic" } else { "by hand" });
    for line in app.share_lines() {
        println!("  {line}");
    }
    if id.starts_with("cnf-") {
        println!(
            "LarpCity: weak-card preset {}, button icons {} (LARP_PROMPTS={})",
            if ctx.cnf.weak { "on" } else { "off" },
            app.prompts.key(),
            ctx.cnf.prompts
        );
    }
    let layer = app.layers.iter().find(|l| l.id == id).ok_or(format!("no fork named {id}"))?;
    let mut steps = Vec::new();
    if !app.present(layer) {
        // not in the package: what would build it; the start itself is known once it is built
        println!("\n{} is not in the package yet.", layer.label);
        steps.push(layers::build_step(&ctx, id).ok_or("no repository to build it from (source= in data/play.cfg)")?);
    } else {
        // the forks' cards follow their releases: one the player said yes to is built before the start (once)
        match ctx.follows(id).filter(|(fork, r)| fork.due(&ctx.root, r)) {
            Some((fork, r)) if fork.wanted(&ctx.root, r) => {
                println!(
                    "\n{0} {1} is out and you said yes to it: its build comes first, once (a failed one leaves the {0} that is here).",
                    fork.name,
                    r.version.text()
                );
                steps.extend(layers::build_step(&ctx, id));
            }
            Some((fork, r)) if offer::choice(&ctx.root, &fork.offer_key(r)).is_none() => println!(
                "\n{} {} is out: Play in the window asks whether to update (not answered yet).",
                fork.name,
                r.version.text()
            ),
            Some((fork, r)) => {
                println!("\n{} {} is out: skipped here.", fork.name, r.version.text())
            }
            None => {}
        }
        steps.extend(layers::plan(&ctx, id)?);
    }
    for st in steps {
        println!(
            "\n# {} (marker: {:?}, tries {}, required {})",
            st.label,
            st.marker.as_ref().map(|m| &m.0),
            st.tries,
            st.required
        );
        for (k, v) in &st.env {
            println!("  {k}={v}");
        }
        println!("  {} {}", st.exe.display(), st.args.join(" "));
        // the command line as it would be started (built, not run)
        let started = match ctx.os {
            Os::Linux => format!("{:?}", run::describe(&ctx, id, &st)?),
            Os::Windows => match (&ctx.cpus, &st.via) {
                (Some(c), layers::Via::Proton) => format!("(the program itself, held to processors {})", fit::ranges(c)),
                _ => String::from("(the program itself)"),
            },
        };
        println!("  => {started}");
    }
    Ok(())
}

/// `PlayVice --build <layer>`: builds a layer that is not in the package yet from its source, in the terminal.
pub(super) fn build_now(id: &str) -> Result<(), String> {
    let app = App::new();
    let layer = app.layers.iter().find(|l| l.id == id).ok_or(format!("no fork named {id}"))?;
    // the build needs no game folder
    let ctx = app.ctx(PathBuf::new());
    // the forks' cards follow their releases: one after the engine that is here is built too
    let due = ctx.follows(id).filter(|(fork, r)| fork.due(&ctx.root, r) && fork.takes(&ctx.root, r));
    if app.present(layer) && due.is_none() {
        println!("{} is in the package already.", layer.label);
        return Ok(());
    }
    if let Some((fork, r)) = due {
        println!("{} {} is out: building it.", fork.name, r.version.text());
        fork.tried(&ctx.root, r);
    }
    let st = layers::build_step(&ctx, id)
        .ok_or("no repository to build it from (source= in data/play.cfg, or a folder \"source\" in the package)")?;
    let status = std::process::Command::new(&st.exe)
        .args(&st.args)
        .envs(st.env.iter().cloned())
        .current_dir(&st.cwd)
        .status()
        .map_err(|e| e.to_string())?;
    let done = status.success()
        && app.present(layer)
        && due.is_none_or(|(fork, r)| !fork.due(&ctx.root, r) && fork.built(&ctx.root).as_deref() == Some(r.commit.as_str()));
    if done { Ok(()) } else { Err(format!("the build of {} did not finish ({status})", layer.label)) }
}

/// What a LarpCity build recommends for this PC: larp's own `recommend` command (since v1.3.1: its table of what
/// players' reports say works best on a card of this kind and memory), started without a window as the game's
/// step is, with `recommend <game>` in the place of `run <game> --execute`. `apply` has it write its lines into
/// the build's settings. Gives what it printed.
pub(super) fn recommend_run(mut ctx: layers::Ctx, id: &str, apply: bool) -> Result<String, String> {
    if let Some(u) = run::other_game_running().filter(|u| u.starts_with(&format!("play-{id}-"))) {
        return Err(format!("{u} is running"));
    }
    let none = "this build has no recommendations of its own (LarpCity has them since v1.3.1)";
    if !layers::larp_like(id) {
        return Err(none.into());
    }
    ctx.ask = Some(if apply { vec!["recommend".to_string(), "--apply".to_string()] } else { vec!["recommend".to_string()] });
    let mut st = layers::plan(&ctx, id)?.pop().ok_or("nothing to start")?;
    (st.headless, st.null_sound, st.defaults, st.marker, st.watch) = (true, true, None, None, None);
    let logs = ctx.root.join("data").join("logs");
    std::fs::create_dir_all(&logs).map_err(|e| e.to_string())?;
    // Linux: the build's own words are in its data folder's logs (the start's batch file sends them there)
    let asked = ctx.data(run::shared_data(id).unwrap_or(id)).join("logs").join(format!("ask-{id}.log"));
    let _ = std::fs::remove_file(&asked);
    let log = logs.join(format!("recommend-{id}.log"));
    let mut started = run::start(&ctx, id, &st, &log)?;
    let t0 = std::time::Instant::now();
    while started.child.try_wait().map_err(|e| e.to_string())?.is_none() {
        if t0.elapsed() > Duration::from_secs(180) {
            run::stop(&mut started);
            let _ = started.child.wait();
            return Err("no answer in three minutes".into());
        }
        std::thread::sleep(Duration::from_millis(300));
    }
    let read = |f: &Path| std::fs::read(f).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
    recommend_text(&read(&asked)).or_else(|| recommend_text(&read(&log))).ok_or_else(|| none.to_string())
}

/// larp's answer out of everything a start under Proton prints: from its line "this PC" on, without the lines of
/// Wine and of the log (which have a time or a channel in front).
pub(super) fn recommend_text(log: &str) -> Option<String> {
    let lines: Vec<&str> = log.lines().map(|l| l.trim_end()).skip_while(|l| !l.starts_with("this PC")).collect();
    let noise = |l: &str| {
        l.contains("fixme:")
            || l.contains("err:")
            || l.contains("warn:")
            || l.starts_with("wine")
            || l.starts_with("20") && l.contains("Z ")
            || l.starts_with("[larp exited")
            || l.starts_with("Nothing was changed.")
    };
    let kept: Vec<&str> = lines.into_iter().filter(|l| !noise(l)).collect();
    (!kept.is_empty()).then(|| kept.join("\n").trim_end().to_string())
}

/// `PlayVice --test <layer> <seconds>`: a start without a window (gamescope's headless screen, at most 30 frames a
/// second, or PLAY_TEST_RATE), the game stopped after the given seconds; prints what each step did.
pub(super) fn test_run(id: &str, secs: u64) -> Result<(), String> {
    windowless(id, secs, false).map(|_| ())
}

/// What a measurement presses on the controller (larp's own scripted input): A every five seconds until the save
/// the game's first menu offers has had time to load, then nothing, so that the same scene stands still.
pub(super) fn measure_script() -> String {
    let mut out = String::from("# PlayVice's measurement: into the save, then stand still\n");
    for t in (20..=90).step_by(5) {
        out.push_str(&format!("{t}s press A\n"));
    }
    out
}

/// `PlayVice --measure <card> <seconds>`: a start without a window that loads the save, stands still and stops:
/// the same scene every time, with frame generation off and the frame cap at 60, so that two cards or two
/// settings can be compared. Gives what it came to (kept in data/measure.txt), read from the layer's own log.
pub(super) fn measure_run(id: &str, secs: u64) -> Result<perf::Measured, String> {
    let began = std::time::SystemTime::now();
    let (root, folder, label) = windowless(id, secs, true)?;
    // this start's logs: read, and out of the way of "the last session", which is for what was played
    let mut found = None;
    for log in perf::logs(&root, &folder, &[id])
        .into_iter()
        .filter(|l| l.metadata().and_then(|m| m.modified()).is_ok_and(|t| t >= began))
    {
        let name = log.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let kept = log.with_file_name(if let Some(rest) = name.strip_prefix("play-") {
            format!("measure-{rest}")
        } else {
            format!("measure-{name}")
        });
        let log = if std::fs::rename(&log, &kept).is_ok() { kept } else { log };
        if found.is_none() {
            // (without the first half minute in the world, in which it is still coming in)
            found = perf::session_after(&log, 6).map(|s| (s, perf::card_use(&log)));
        }
    }
    let (s, (card, mem_mb)) = found.ok_or(format!("the game did not get into its world in {secs} seconds: no save that its first menu offers, or its pipelines were still being made"))?;
    let m = perf::Measured {
        when: began.duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0),
        id: id.to_string(),
        label,
        median: s.median,
        low: s.low,
        high: s.high,
        slow: s.slow,
        samples: s.samples,
        card,
        mem_mb,
    };
    perf::keep(&root, &m);
    Ok(m)
}

/// A start without a window; the root, the card's data folder and its label. `measure`: for a measurement.
pub(super) fn windowless(id: &str, secs: u64, measure: bool) -> Result<(PathBuf, String, String), String> {
    if let Some(u) = run::other_game_running() {
        return Err(format!("{u} is running"));
    }
    let app = App::new();
    let game_dir = game_folder(Path::new(app.game_text.trim())).ok_or("no game folder set (data/play.cfg game_dir=...)")?;
    let ctx = app.ctx(game_dir);
    if layers::larp_like(id) && !installs::is(id) {
        mods::ready(ctx.os, &ctx.root, id, run::shared_data(id).unwrap_or(id)).unwrap_or_else(|e| println!("mods: {e}"));
    }
    let steps = layers::plan(&ctx, id)?;
    std::fs::create_dir_all(ctx.root.join("data").join("logs")).map_err(|e| e.to_string())?;
    let count = steps.len();
    let folder = run::shared_data(id).unwrap_or(id).to_string();
    let label = steps.last().map(|s| s.label.clone()).unwrap_or_default();
    for (n, mut st) in steps.into_iter().enumerate() {
        if let Some((file, value)) = &st.marker
            && std::fs::read_to_string(file).ok().as_deref() == Some(value.as_str())
        {
            println!("{}: done before, skipped", st.label);
            continue;
        }
        st.headless = true;
        st.null_sound = n + 1 == count;
        if measure && n + 1 == count {
            let script = ctx.data(&folder).join("measure-input.txt");
            std::fs::write(&script, measure_script()).map_err(|e| format!("{}: {e}", script.display()))?;
            let script = ctx.win(&script);
            // (the variables win over the settings file, which is not written)
            for pre in ["LARP", "LEILA", "SUSPECT"] {
                st.env.extend([
                    (format!("{pre}_INPUT_SCRIPT"), script.clone()),
                    (format!("{pre}_FRAME_GENERATION"), "off".into()),
                    (format!("{pre}_FRAME_RATE"), "60".into()),
                    (format!("{pre}_NO_MODS"), "1".into()),
                ]);
            }
        }
        // PLAY_TEST_SCRIPT: larp's scripted controller input for the game itself (a file inside the card's data
        // folder, which the sandbox shows the game), so that a start nobody plays can load a save
        if n + 1 == count
            && let Some(script) = std::env::var_os("PLAY_TEST_SCRIPT").map(PathBuf::from).filter(|f| f.is_file())
        {
            let script = ctx.win(&script);
            st.env.extend(["LARP", "LEILA", "SUSPECT"].map(|pre| (format!("{pre}_INPUT_SCRIPT"), script.clone())));
        }
        // PLAY_TEST_ENV="NAME=value NAME=value": variables for the game itself (the sandbox passes on none of this
        // program's own), to try a switch of the layer
        if n + 1 == count {
            st.env.extend(
                std::env::var("PLAY_TEST_ENV")
                    .unwrap_or_default()
                    .split_whitespace()
                    .filter_map(|w| w.split_once('='))
                    .map(|(k, v)| (k.to_string(), v.to_string())),
            );
        }
        // PLAY_TEST_RATE: another limit than 30 a second; 0 for none (a measurement of what a build can do)
        let rate = std::env::var("PLAY_TEST_RATE")
            .ok()
            .filter(|r| r.parse::<u32>().is_ok())
            .unwrap_or_else(|| if measure { "0" } else { "30" }.into());
        if rate != "0" {
            st.env.extend([("VKD3D_FRAME_RATE".into(), rate.clone()), ("DXVK_FRAME_RATE".into(), rate)]);
        }
        let limit = Duration::from_secs(if n + 1 == count { secs } else { 3600 });
        let log = run::log_path(&ctx.root, id);
        let t0 = std::time::Instant::now();
        let mut started = run::start(&ctx, id, &st, &log)?;
        let code = loop {
            if let Some(status) = started.child.try_wait().map_err(|e| e.to_string())? {
                break Some(started.code(status));
            }
            if t0.elapsed() >= limit {
                run::stop(&mut started);
                let _ = started.child.wait();
                break None;
            }
            std::thread::sleep(Duration::from_millis(500));
        };
        let t = t0.elapsed().as_secs();
        match code {
            Some(c) => println!("{}: ended with {c:?} after {t} s; log {}", st.label, log.display()),
            None => println!("{}: still running after {t} s, stopped; log {}", st.label, log.display()),
        }
        if let (Some(Some(0)), Some((file, value))) = (code, &st.marker) {
            let _ = std::fs::write(file, value);
        }
        // sleep a moment so the next step's log gets its own name
        std::thread::sleep(Duration::from_secs(1));
    }
    Ok((ctx.root.clone(), folder, label))
}

/// Runs the command PlayVice was started with. False: there is none, so the window opens.
pub(super) fn command(args: &[String]) -> bool {
    // `PlayVice --icon <file.png>`: the window's icon as a picture, for a desktop shortcut
    if args.len() == 3 && args[1] == "--icon" {
        if let Err(e) = std::fs::write(&args[2], theme::icon_png(256)) {
            eprintln!("{e}");
        }
        return true;
    }
    if (args.len() == 3 || args.len() == 4) && args[1] == "--measure" {
        match measure_run(&args[2], args.get(3).and_then(|s| s.parse().ok()).unwrap_or(200)) {
            Ok(m) => println!("{}", m.text()),
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        return true;
    }
    if (args.len() == 3 || args.len() == 4 && args[3] == "--apply") && args[1] == "--recommend" {
        let app = App::new();
        let done = game_folder(Path::new(app.game_text.trim()))
            .ok_or_else(|| "no game folder set (data/play.cfg game_dir=...)".to_string())
            .and_then(|dir| recommend_run(app.ctx(dir), &args[2], args.len() == 4));
        match done {
            Ok(text) => println!("{text}"),
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        return true;
    }
    // `PlayVice --log`: the text of COPY LOG, for a PC where the window does not come up
    if args.len() == 2 && args[1] == "--log" {
        println!("{}", App::new().help_text("asked from the command line"));
        return true;
    }
    if args.len() == 4 && args[1] == "--test" {
        if let Err(e) = test_run(&args[2], args[3].parse().unwrap_or(180)) {
            eprintln!("{e}");
        }
        return true;
    }
    if args.len() == 3 && args[1] == "--build" {
        if let Err(e) = build_now(&args[2]) {
            eprintln!("{e}");
            std::process::exit(1);
        }
        return true;
    }
    // `PlayVice --touchpad <unit>`: the touchpad key by hand, for a game that is already running in that systemd
    // scope (`play-cnf-rc-s-1234`); ends with it
    #[cfg(target_os = "linux")]
    if args.len() == 3 && args[1] == "--touchpad" {
        let unit = format!("{}.scope", args[2].trim_end_matches(".scope"));
        let asked = std::cell::Cell::new(std::time::Instant::now());
        let gone = || {
            if asked.get().elapsed() < Duration::from_secs(5) {
                return false;
            }
            asked.set(std::time::Instant::now());
            !std::process::Command::new("systemctl")
                .args(["--user", "is-active", "--quiet", &unit])
                .status()
                .is_ok_and(|s| s.success())
        };
        if let Err(e) = touchpad::run(gone) {
            eprintln!("{e}");
            std::process::exit(1);
        }
        return true;
    }
    // `PlayVice --releases`: the start's look at larp's releases, by itself and with its outcome said
    if args.len() == 2 && args[1] == "--releases" {
        let (root, os, card) = (root(), system::os(), system::gpu().vendor);
        let flavor = larp::Flavor::of(os, card);
        match larp::check(flavor, &larp::load(&root, flavor)) {
            Ok(found) => {
                let new = larp::remember(&root, flavor, &found);
                println!(
                    "{} release tags of this PC's build at {} and {} ({}).",
                    found.len(),
                    larp::REPOS[0],
                    larp::REPOS[1],
                    if new { "some of them new here" } else { "none new here" }
                );
                println!("PlayVice has cards up to LarpCity {}.", larp::base(os, &root).text());
                for r in releases_shown(&root, os, card) {
                    println!(
                        "card: LarpCity {} ({}, commit {}), folder {}",
                        r.version.text(),
                        r.tag,
                        r.commit,
                        r.version.folder()
                    );
                }
            }
            Err(e) => eprintln!("{e}"),
        }
        for fork in leila::LINES {
            let name = fork.name;
            match fork.check() {
                Ok(found) => {
                    let new = fork.remember(&root, &found);
                    println!(
                        "{} release tags at {} ({}).",
                        found.len(),
                        fork.repos[0],
                        if new { "some of them new here" } else { "none new here" }
                    );
                    match fork.newest(&root) {
                        Some(r) => println!(
                            "{name}'s card follows {name} {} ({}, commit {}); built here: {}.",
                            r.version.text(),
                            r.tag,
                            r.commit,
                            if fork.due(&root, &r) { "not yet" } else { "yes, or tried" }
                        ),
                        None => println!("{name}'s card is at {name} {}: nothing newer.", fork.base.text()),
                    }
                }
                Err(e) => eprintln!("{e}"),
            }
        }
        return true;
    }
    // `PlayVice --update`: the start's look at the update address, by itself and with its outcome said
    if args.len() == 2 && args[1] == "--update" {
        let cfg = Config::load(&root());
        let exe = std::env::current_exe().ok().and_then(|p| p.canonicalize().ok()).map(|p| system::plain(&p));
        match (exe, update::source(cfg.get("update"))) {
            (Some(exe), Some(from)) => {
                update::clean(&exe);
                match update::run(&from, &exe, &root().join("data").join("update")) {
                    Ok(Some(v)) => println!("PlayVice {v} is installed in the place of {} (from {from}).", update::VERSION),
                    Ok(None) => println!("PlayVice {} is the newest at {from}.", update::VERSION),
                    Err(e) => eprintln!("No update: {e}"),
                }
            }
            _ => eprintln!("No update address: update= in data/play.cfg, or PLAY_UPDATE_URL when PlayVice is built."),
        }
        return true;
    }
    if args.len() == 3 && args[1] == "--print" {
        if let Err(e) = print_plan(&args[2]) {
            eprintln!("{e}");
        }
        return true;
    }
    false
}
