//! Building and starting on a thread of its own.
use super::*;

/// Starts one step and waits for its end, or for Stop.
pub(super) fn run_step(
    ctx: &Ctx,
    id: &str,
    st: &layers::Step,
    shared: &Arc<Mutex<Shared>>,
    status: String,
) -> Result<Ran, String> {
    let log = run::log_path(&ctx.root, id);
    {
        let mut s = shared.lock().unwrap();
        s.status = status;
        s.log = Some(log.clone());
    }
    let mut started = run::start(ctx, id, st, &log)?;
    // the game itself (not a preparation step) of a LarpCity card: the touchpad click as larp's first-person key
    let key = ctx.cnf.touchpad && id.starts_with("cnf-") && !st.headless && st.marker.is_none();
    #[cfg(target_os = "linux")]
    let _key = key.then(touchpad::Running::start);
    #[cfg(not(target_os = "linux"))]
    let _ = key;
    // Linux: the game is over when its program or its gamescope window is gone, also while something of the start
    // lingers (Alt+F4 ends gamescope, and what was left kept the start "playing" until Stop). Looked at each second;
    // gone for four seconds, after it was there, ends the start as Stop does.
    let mut watch: Vec<(String, bool)> = match (&st.watch, &started.unit) {
        (Some(program), Some(_)) => [Some(program.clone()), ctx.gamescope.then(|| "gamescope".to_string())]
            .into_iter()
            .flatten()
            .map(|n| (n, false))
            .collect(),
        _ => Vec::new(),
    };
    let (mut looked, mut gone) = (std::time::Instant::now(), None::<std::time::Instant>);
    loop {
        if shared.lock().unwrap().stop {
            run::stop(&mut started);
            let _ = started.child.wait();
            return Ok(Ran::Stopped);
        }
        match started.child.try_wait() {
            Ok(Some(status)) => return Ok(Ran::Code(started.code(status))),
            Ok(None) => std::thread::sleep(Duration::from_millis(300)),
            Err(e) => return Err(e.to_string()),
        }
        if let (false, Some(unit), true) = (watch.is_empty(), &started.unit, looked.elapsed() >= Duration::from_secs(1)) {
            looked = std::time::Instant::now();
            let names: Vec<&str> = watch.iter().map(|(n, _)| n.as_str()).collect();
            if let Some(there) = run::runs_in(unit, &names) {
                let mut missing = false;
                for ((_, seen), now) in watch.iter_mut().zip(there) {
                    missing |= *seen && !now;
                    *seen |= now;
                }
                gone = if missing { gone.or(Some(looked)) } else { None };
                if gone.is_some_and(|t| t.elapsed() >= Duration::from_secs(4)) {
                    run::stop(&mut started);
                    let _ = started.child.wait();
                    return Ok(Ran::Closed);
                }
            }
        }
    }
}

/// A layer that is not in the package yet is built from its source first (once). Then the steps of its start, one
/// after the other; the last is the game.
/// Before the game starts: what follows the player to this build (follow.rs). Its first cache, as a copy of the
/// cache of the build of its line that was played last; and the save that is furthest on this PC, for a build that
/// had none when Play was pressed, or for every build when the player chose "always". Gives what to say after
/// "Playing ...", or None when Stop ended the copy.
pub(super) fn follow_in(ctx: &Ctx, id: &str, own: &Path, had_save: bool, shared: &Arc<Mutex<Shared>>) -> Option<String> {
    let say = |text: String| shared.lock().unwrap().status = text;
    let gb = |bytes: u64| format!("{} GB", (bytes + (1 << 29)) >> 30);
    let mut note = String::new();
    if !follow::has_cache(own)
        && let Some(from) = follow::pipelines_from(&ctx.places, own, follow::Line::of(id))
    {
        let cache = from.root.join("cache");
        say(format!("Looking at the pipelines of {}...", from.name));
        let need = follow::size(&cache);
        // room for the copy, and some left for what the game writes
        if system::free_gib(&ctx.root).is_some_and(|free| free < (need >> 30) + 10) {
            note = format!(" No room to copy the pipelines of {} ({}): this build makes its own.", from.name, gb(need));
        } else {
            say(format!("Copying the pipelines of {} for this build (once, {})...", from.name, gb(need)));
            match follow::copy_cache(&cache, own, &|| shared.lock().unwrap().stop) {
                Ok(true) => note = format!(" It has the pipelines of {}.", from.name),
                Ok(false) => return None,
                Err(e) => note = format!(" The pipelines of {} were not copied ({e}): this build makes its own.", from.name),
            }
        }
    }
    if ctx.follow != follow::Mode::Never && (!had_save || ctx.follow == follow::Mode::Always) {
        let title = saves::title_dir(own);
        let mine = saves::mark(&title);
        if let Some((from, _)) = follow::newest(&ctx.places, own, mine.as_ref(), true) {
            match saves::import(&from.title, &title, &own.join("save-backups")) {
                Ok(_) => note.push_str(&format!(" Your newest save came along ({}).", from.name)),
                Err(e) => note.push_str(&format!(" The save of {} was not brought here: {e}", from.name)),
            }
        }
    }
    Some(note)
}

pub(super) fn worker(ctx: &Ctx, layer: &layers::Layer, shared: &Arc<Mutex<Shared>>) -> Result<String, String> {
    let id = layer.id;
    if let Some(why) = layers::refused(id, ctx.gpu.vendor) {
        return Err(why);
    }
    std::fs::create_dir_all(ctx.root.join("data").join("logs")).map_err(|e| e.to_string())?;
    // what follows the player to this build (follow.rs): a build of PlayVice's own, and whether it had a save when
    // Play was pressed
    let folder = run::shared_data(id).unwrap_or(id);
    let own = (layers::larp_like(id) && installs::of(&ctx.installs, id).is_none()).then(|| ctx.data(folder));
    let had_save = own.as_ref().is_some_and(|o| saves::mark(&saves::title_dir(o)).is_some());
    let file = ctx.layers().join(layer.file_on(ctx.os, ctx.gpu.vendor));
    // Leila: an engine that is here already (a Leila install's) is as good as one built here
    let file = leila::bin(&ctx.root, &ctx.installs).filter(|_| leila::is(id)).map(|b| b.join("leila.exe")).unwrap_or(file);
    if !file.is_file() && installs::is(id) {
        return Err(format!("{} is not there any more. Was the install moved or removed?", file.display()));
    }
    // a release's card that was built from another commit than the release's is built again (on the day v1.3.1
    // came out, larp's own site still named an older commit for that tag)
    let stale = larp::of(&ctx.releases, id)
        .is_some_and(|r| layers::built_commit(&ctx.layers().join(r.version.folder())).is_some_and(|c| c != r.commit));
    if !file.is_file() || stale {
        let st = layers::build_step(ctx, id).ok_or_else(|| {
            format!("{} is not on this PC, and PlayVice could not write the scripts that build it.", layer.label)
        })?;
        let status = if st.window {
            format!("Building {}: a window has opened for it. It asks before it installs anything; answer there.", layer.label)
        } else if layers::ready(id) {
            format!("Downloading {} from its makers (once; the next starts are quick)...", layer.label)
        } else {
            format!(
                "Building {} from its source{} (once; this takes a while)...",
                layer.label,
                ctx.work.as_ref().map(|w| format!(" in {}", w.display())).unwrap_or_default()
            )
        };
        shared.lock().unwrap().tail = !st.window;
        mods::keep(&ctx.root, folder)?;
        let ran = run_step(ctx, id, &st, shared, status);
        let _ = mods::restore(&ctx.root, folder);
        shared.lock().unwrap().tail = false;
        match ran? {
            // (a build has no window to close: `Closed` does not come here)
            Ran::Stopped | Ran::Closed => return Ok("Stopped.".into()),
            Ran::Code(Some(0)) if file.is_file() => {}
            Ran::Code(_) if st.window => {
                return Err(format!(
                    "the build of {} did not finish. Press Play again once what its window named is done",
                    layer.label
                ));
            }
            Ran::Code(c) => return Err(format!("the build of {} ended with code {c:?}; see the log", layer.label)),
        }
    }
    // The forks' cards follow their releases: one after the engine that is here, which the player said yes to, is
    // built first, once. A build that does not end well leaves the engine that was there, and the game starts with it.
    if let Some((fork, r)) = ctx.follows(id).filter(|(fork, r)| fork.wanted(&ctx.root, r))
        && let Some(st) = layers::build_step(ctx, id)
    {
        fork.tried(&ctx.root, r);
        let name = format!("{} {}", fork.name, r.version.text());
        let status = if st.window {
            format!("{name} is out: a window has opened to build it. It asks before it installs anything; answer there.")
        } else if fork.ready {
            format!("{name} is out: downloading it from its makers...")
        } else {
            format!("{name} is out: building it from its source (once; this takes a while)...")
        };
        shared.lock().unwrap().tail = !st.window;
        let ran = mods::keep(&ctx.root, folder).and_then(|()| run_step(ctx, id, &st, shared, status));
        let _ = mods::restore(&ctx.root, folder);
        shared.lock().unwrap().tail = false;
        match ran {
            Ok(Ran::Stopped) => {
                fork.untried(&ctx.root);
                return Ok("Stopped.".into());
            }
            Ok(Ran::Code(Some(0))) if !fork.due(&ctx.root, r) => {}
            _ => {
                // a download can fail for a moment: the next Play tries again
                if fork.ready {
                    fork.untried(&ctx.root);
                }
                shared.lock().unwrap().status =
                    format!("{name} did not come (see the log): playing with the {} that is here.", fork.name)
            }
        }
    }
    // VISE that a new version of the build left behind, and the mods folder where this build looks for it
    let mut mods_note = mods::restore(&ctx.root, folder).err().unwrap_or_default();
    if layers::larp_like(id)
        && !installs::is(id)
        && !ctx.cnf.mods_off.contains(folder)
        && let Err(e) = mods::ready(ctx.os, &ctx.root, id, folder)
    {
        mods_note = format!("{mods_note} The mods are not loaded in this start: {e}.");
    }
    let steps = layers::plan(ctx, id)?;
    let count = steps.len();
    let mut last_code = None;
    for (n, st) in steps.iter().enumerate() {
        if let Some((file, value)) = &st.marker
            && std::fs::read_to_string(file).ok().as_deref() == Some(value.as_str())
        {
            continue;
        }
        let mut ok = false;
        // the game is next: the pipelines and the save that follow the player come here first
        let mut note = String::new();
        if let (Some(own), true) = (&own, n + 1 == count) {
            match follow_in(ctx, id, own, had_save, shared) {
                Some(said) => note = said,
                None => return Ok("Stopped.".into()),
            }
        }
        if n + 1 == count && !mods_note.is_empty() {
            note = format!("{note} {}", mods_note.trim());
        }
        // PlayVice's own choices go into the layer's settings file, where its menu can change them
        if let Some((ini, defaults)) = st.defaults.as_ref().filter(|(_, d)| !d.is_empty()) {
            layers::write_defaults(ini, defaults);
        }
        // the switch AS ITS MAKERS SET IT: a build that started with it stays without PlayVice's choices
        if let Some((ini, _)) = st.defaults.as_ref().filter(|(ini, _)| ctx.cnf.makers && ini.is_file()) {
            let _ = layers::settle_defaults(ini, layers::OURS.iter().map(|k| k.to_string()));
        }
        for attempt in 1..=st.tries.max(1) {
            if shared.lock().unwrap().stop {
                return Ok("Stopped.".into());
            }
            let status = if attempt > 1 {
                format!("{} (try {attempt} of {})", st.label, st.tries)
            } else if n + 1 == count {
                format!("Playing {}.{note}", st.label)
            } else {
                format!("{}...", st.label)
            };
            let game = n + 1 == count;
            if game {
                shared.lock().unwrap().playing = Some(std::time::Instant::now());
            }
            let ran = run_step(ctx, id, st, shared, status);
            if game {
                shared.lock().unwrap().playing = None;
            }
            let code = match ran? {
                Ran::Stopped => return Ok("Stopped.".into()),
                // its window was closed: the game has ended
                Ran::Closed => Some(0),
                Ran::Code(c) => c,
            };
            last_code = code;
            if code == Some(0) {
                ok = true;
                break;
            }
        }
        if ok {
            if let Some((file, value)) = &st.marker {
                let _ = std::fs::write(file, value);
            }
        } else if st.required && n + 1 < count {
            return Err(format!("{} ended with code {:?}; see the log", st.label, last_code));
        }
    }
    let said: String = match last_code {
        Some(0) | None => "The game has ended.".into(),
        Some(c) => format!("The game ended with code {c}; see the log."),
    };
    Ok(said)
}

/// The last line of a log that says something (a build's progress), cut to fit the window.
pub(super) fn last_line(log: &Path) -> Option<String> {
    let text = std::fs::read(log).ok()?;
    let text = String::from_utf8_lossy(&text[text.len().saturating_sub(4096)..]).into_owned();
    let line = text.lines().rev().map(str::trim).find(|l| !l.is_empty())?;
    Some(line.chars().take(120).collect())
}

pub(super) fn open_folder(dir: &Path) {
    let _ = std::fs::create_dir_all(dir);
    let mut cmd = std::process::Command::new(if cfg!(windows) { "explorer" } else { "xdg-open" });
    let _ = cmd.arg(dir).spawn();
}

/// Copies the saves that changed (copies.rs) and keeps what came of it for the Saves tab. A failure is also said
/// in the status line, unless something is going on.
pub(super) fn copy_saves(root: &Path, place: &Path, shared: &Arc<Mutex<Shared>>) {
    let done = copies::keep(root, place);
    let mut s = shared.lock().unwrap();
    if let (Err(e), false) = (&done, s.busy) {
        s.status = format!("Your saves were not copied to {}: {e}", place.display());
    }
    s.copies_note = Some(done.map(|_| ()));
}
