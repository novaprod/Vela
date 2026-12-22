//! Starts games, notices when they open and close, and counts the time played.

use crate::{
    apps,
    library::{is_helper, normal, Game, Launch},
    store::{self, Session},
    App,
};
use serde::Serialize;
use std::{
    collections::{HashMap, HashSet},
    path::Path,
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
    thread,
    time::{Duration, Instant},
};
use windows::Win32::{
    Foundation::CloseHandle,
    System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS},
};

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    Launching,
    Running,
}

#[derive(Clone, Debug, Serialize)]
pub struct Run {
    pub id: String,
    pub phase: Phase,
    pub started: u64,
    pub secs: u64,
    /// Started from outside Vela, so Vela stays out of the way when it ends.
    pub external: bool,
    /// The processes that make up the game, also used to close it.
    #[serde(skip)]
    pub pids: HashSet<u32>,
    /// Their file names, so a game is still known when its path cannot be read.
    #[serde(skip)]
    pub names: HashMap<u32, String>,
    /// What was already running when Vela started the game: only what appears
    /// from then on can be it.
    #[serde(skip)]
    pub at_launch: HashSet<u32>,
    #[serde(skip)]
    pub window: isize,
    #[serde(skip)]
    missing: u8,
    #[serde(skip)]
    since: Instant,
    /// A window that may be the game, seen full screen once already.
    #[serde(skip)]
    adopting: Option<isize>,
    /// Vela has already come up because the game's windows were gone.
    #[serde(skip)]
    shown: bool,
}

impl Run {
    fn new(id: &str, phase: Phase, external: bool) -> Self {
        Self {
            id: id.into(),
            phase,
            started: store::now(),
            secs: 0,
            external,
            pids: HashSet::new(),
            names: HashMap::new(),
            at_launch: HashSet::new(),
            window: 0,
            missing: 0,
            since: Instant::now(),
            adopting: None,
            shown: false,
        }
    }

    /// Remembers recognised processes even before a window says play has begun.
    fn remember(&mut self, set: HashMap<u32, String>) {
        self.names = set;
        self.pids = self.names.keys().copied().collect();
        self.adopting = None;
    }

    /// The game has a window: from now on it counts as played.
    fn begin(&mut self, window: isize, set: HashMap<u32, String>) {
        self.phase = Phase::Running;
        self.started = store::now();
        self.window = window;
        self.remember(set);
    }
}

/// A launch the player stopped, which a store may still carry out.
static NEXT_CANCELLED: AtomicU64 = AtomicU64::new(1);

#[derive(Clone)]
pub struct Cancelled {
    /// Separates two cancellations of the same game, even within one second.
    serial: u64,
    run: Run,
    /// When the player cancelled.
    since: Instant,
    /// When the game first showed a window, if ever.
    window: Option<Instant>,
    /// Last time its windows were asked to close.
    asked: Option<Instant>,
    /// Whether Vela was the front window when the player cancelled.
    front: bool,
}

impl Cancelled {
    pub fn new(run: Run, front: bool) -> Self {
        Self { serial: NEXT_CANCELLED.fetch_add(1, Ordering::Relaxed), run, since: Instant::now(), window: None, asked: None, front }
    }
}

pub fn launch(app: &App, game: &Game) -> Result<(), String> {
    // The player changed their mind about a cancelled launch of the same game.
    app.cancelled.lock().unwrap().retain(|c| c.run.id != game.id);
    let mut run = Run::new(&game.id, Phase::Launching, false);
    // Only processes that appear from now on can be the game.
    run.at_launch = running().keys().copied().collect();
    *app.run.lock().unwrap() = Some(run);
    app.send_run();
    let started = match &game.launch {
        Launch::Uri { target } => apps::open(target).then_some(()).ok_or_else(|| "open".to_string()),
        Launch::Exe { target, args, cwd, env } => start_program(target, args, cwd.as_deref(), env),
    };
    if started.is_err() {
        *app.run.lock().unwrap() = None;
        app.send_run();
    }
    started
}

fn start_program(target: &str, args: &[String], cwd: Option<&str>, env: &[(String, String)]) -> Result<(), String> {
    let path = Path::new(target);
    if !path.is_file() {
        return Err("missing".into());
    }
    // Shortcuts and scripts are opened the way a double click would.
    if !path.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe")) {
        return apps::open(target).then_some(()).ok_or_else(|| "open".into());
    }
    // From the Store package only the desktop can start a game outside of it.
    // Variables for the game cannot travel that way; no store needs them.
    #[cfg(feature = "store")]
    {
        let folder = cwd.filter(|d| Path::new(d).is_dir()).map(Path::new).or(path.parent()).unwrap_or(path).to_string_lossy();
        if !env.is_empty() {
            return Err("environment".into());
        }
        return apps::start(target, &command_line(args), &folder).then_some(()).ok_or_else(|| "open".into());
    }
    #[cfg(not(feature = "store"))]
    start_directly(path, target, args, cwd, env)
}

/// Arguments as one line, quoted the way Windows programs take them apart.
#[cfg(any(feature = "store", test))]
fn command_line(args: &[String]) -> String {
    let quoted = |text: &str| {
        let mut out = String::from("\"");
        let mut slashes = 0;
        for c in text.chars() {
            match c {
                '\\' => slashes += 1,
                '"' => {
                    // Slashes before a quote count double, and the quote needs its own.
                    out.push_str(&"\\".repeat(slashes + 1));
                    slashes = 0;
                }
                _ => slashes = 0,
            }
            out.push(c);
        }
        out.push_str(&"\\".repeat(slashes));
        out.push('"');
        out
    };
    let one = |arg: &String| match arg.split_once('=') {
        Some((name, value)) if value.contains(' ') && name.starts_with("--") => format!("{name}=\"{value}\""),
        _ if arg.is_empty() || arg.contains([' ', '\t', '"']) => quoted(arg),
        _ => arg.clone(),
    };
    args.iter().map(one).collect::<Vec<_>>().join(" ")
}

#[cfg(not(feature = "store"))]
fn start_directly(path: &Path, target: &str, args: &[String], cwd: Option<&str>, env: &[(String, String)]) -> Result<(), String> {
    use std::{os::windows::process::CommandExt, process::Command};
    let mut command = Command::new(path);
    for arg in args {
        // Battle.net reads its option only when the quotes sit inside: --exec="launch Pro"
        match arg.split_once('=') {
            Some((name, value)) if value.contains(' ') && name.starts_with("--") => command.raw_arg(format!("{name}=\"{value}\"")),
            _ => command.arg(arg),
        };
    }
    if let Some(dir) = cwd.filter(|d| Path::new(d).is_dir()) {
        command.current_dir(dir);
    }
    command.envs(env.iter().map(|(k, v)| (k, v)));
    match command.spawn() {
        Ok(_) => Ok(()),
        // 740: the program wants administrator rights. Windows will ask.
        Err(e) if e.raw_os_error() == Some(740) => apps::open(target).then_some(()).ok_or_else(|| "open".into()),
        Err(e) => Err(e.to_string()),
    }
}

/// Every process running right now with its lower-case file name. No path is
/// read, so it is quick.
pub fn running() -> HashMap<u32, String> {
    let mut out = HashMap::new();
    unsafe {
        let Ok(snapshot) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return out };
        let mut entry = PROCESSENTRY32W { dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut more = Process32FirstW(snapshot, &mut entry).is_ok();
        while more {
            out.insert(entry.th32ProcessID, name_of(&entry.szExeFile));
            more = Process32NextW(snapshot, &mut entry).is_ok();
        }
        let _ = CloseHandle(snapshot);
    }
    out
}

/// The file name of a process, always known even when its path is not.
fn name_of(raw: &[u16]) -> String {
    String::from_utf16_lossy(raw).trim_end_matches('\0').to_lowercase()
}

/// Whether none of a run's processes is alive anymore. A pid that the system
/// handed to another program does not keep the game alive.
pub fn gone(names: &HashMap<u32, String>) -> bool {
    let live = running();
    names.iter().all(|(pid, name)| live.get(pid) != Some(name))
}

/// A fresh list for closing a run, including children the game has opened since
/// the last watch tick. A pid is only returned under its current file name.
pub fn current_procs(app: &App, run: &Run) -> HashMap<u32, String> {
    let Some(game) = app.game(&run.id) else { return run.names.clone() };
    let mut processes = Processes::default();
    processes.refresh();
    game_procs(&processes.procs(), &game, Match::of(&game, run.external), std::process::id(), &run.at_launch, &run.names)
}

/// One process as far as the matching rules need it: plain data, so they can be
/// tested without touching Windows.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Proc {
    pub pid: u32,
    pub parent: u32,
    /// Already in the form given by `normal`; empty when it cannot be read.
    pub path: String,
    /// Lower-case file name.
    pub name: String,
}

/// One process: its file name always, its path when it can be read.
#[derive(Clone, Default)]
struct Info {
    path: String,
    name: String,
    parent: u32,
    /// Times in a row the path could not be read.
    tries: u8,
}

/// Process list with paths. A path that cannot be read is asked for again a
/// few times: giving up on the first try made games invisible for good.
#[derive(Default)]
struct Processes {
    list: HashMap<u32, Info>,
}

impl Processes {
    fn refresh(&mut self) {
        let mut alive = HashSet::new();
        unsafe {
            let Ok(snapshot) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return };
            let mut entry = PROCESSENTRY32W { dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
            let mut more = Process32FirstW(snapshot, &mut entry).is_ok();
            while more {
                let pid = entry.th32ProcessID;
                alive.insert(pid);
                let name = name_of(&entry.szExeFile);
                let info = self.list.entry(pid).or_default();
                if info.name != name {
                    // The system gave the pid to another program.
                    *info = Info { name: name.clone(), ..Default::default() };
                }
                info.parent = entry.th32ParentProcessID;
                // The path is missing while a program is starting, or for good.
                if !info.path.ends_with(&name) && info.tries < 10 {
                    info.tries += 1;
                    if let Some(path) = apps::process_path(pid).map(|p| normal(&p)) {
                        if path.ends_with(&name) {
                            info.path = path;
                            info.tries = 0;
                        }
                    }
                }
                more = Process32NextW(snapshot, &mut entry).is_ok();
            }
            let _ = CloseHandle(snapshot);
        }
        self.list.retain(|pid, _| alive.contains(pid));
    }

    /// The plain list the matching rules work on.
    fn procs(&self) -> Vec<Proc> {
        self.list.iter().map(|(pid, i)| Proc { pid: *pid, parent: i.parent, path: i.path.clone(), name: i.name.clone() }).collect()
    }
}

/// `path` is already in the form given by `normal`.
fn belongs(path: &str, game: &Game) -> bool {
    if path.is_empty() || is_helper(Path::new(path)) {
        return false;
    }
    let dir = normal(&game.dir);
    // A folder like "C:\" would match everything.
    if dir.len() > 3 {
        return path.strip_prefix(&dir).is_some_and(|rest| rest.starts_with('\\'));
    }
    !game.exe.is_empty() && path == normal(&game.exe)
}

/// Whose rules decide who is the game.
#[derive(Clone, Copy, PartialEq)]
enum Match {
    /// A store's game: its folder holds the game and nothing else.
    Folder,
    /// Added by the player, started from Vela: its program, anything new from
    /// its folder, and everything those start.
    Own,
    /// Added by the player, started elsewhere: its program and what it starts.
    Outside,
}

impl Match {
    fn of(game: &Game, external: bool) -> Self {
        if game.source != "custom" {
            Match::Folder
        } else if external {
            Match::Outside
        } else {
            Match::Own
        }
    }
}

/// Programs that can be around a game without ever being it: the shell, the
/// system, browsers and store clients. A game may open them, but closing them
/// is not closing the game.
const BLOCKERS: &[&str] = &[
    "explorer", "applicationframehost", "svchost", "dllhost", "runtimebroker", "conhost", "cmd", "powershell",
    "msedge", "msedgewebview2", "chrome", "firefox", "brave", "opera", "vivaldi",
];
const CLIENTS: &[&str] = &["steam", "steamwebhelper", "epicgameslauncher", "galaxyclient", "upc", "eadesktop", "battle.net", "riotclientservices"];

fn stem(name: &str) -> String {
    Path::new(name).file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
}

fn bystander(name: &str) -> bool {
    let stem = stem(name);
    BLOCKERS.contains(&stem.as_str()) || CLIENTS.contains(&stem.as_str())
}

/// The processes that make up the game right now, each with its file name.
/// `seen` joined the run earlier and still count while alive under the same
/// name, so a child is not lost when its launcher closes, and a game whose path
/// went unread is not forgotten. Browsers, store clients, the shell and helper
/// programs never join: these pids are also what closes the game.
fn game_procs(procs: &[Proc], game: &Game, kind: Match, vela: u32, at_launch: &HashSet<u32>, seen: &HashMap<u32, String>) -> HashMap<u32, String> {
    let (exe, dir) = (normal(&game.exe), normal(&game.dir));
    let mine = |p: &Proc| {
        seen.get(&p.pid).is_some_and(|name| name == &p.name)
            || match kind {
                Match::Folder => belongs(&p.path, game),
                Match::Outside => !exe.is_empty() && p.path == exe,
                Match::Own => {
                    (!exe.is_empty() && p.path == exe)
                        || (!at_launch.contains(&p.pid)
                            && ((dir.len() > 3 && p.path.starts_with(&format!("{dir}\\"))) || p.parent == vela))
                }
            }
    };
    let mut set: HashMap<u32, String> = procs.iter().filter(|p| mine(p)).map(|p| (p.pid, p.name.clone())).collect();
    if kind != Match::Folder {
        let roots: HashSet<u32> = set.keys().copied().collect();
        // A store client can lead to the game, but a browser or the shell cannot.
        loop {
            let before = set.len();
            for p in procs {
                // An old process belongs to another launch unless it was a root.
                if kind == Match::Own && at_launch.contains(&p.pid) && !roots.contains(&p.pid) {
                    continue;
                }
                let blocked = BLOCKERS.contains(&stem(&p.name).as_str()) || is_helper(Path::new(&p.name));
                if !blocked && !set.contains_key(&p.pid) && set.contains_key(&p.parent) {
                    set.insert(p.pid, p.name.clone());
                }
            }
            if set.len() == before {
                break;
            }
        }
    }
    let exact: HashSet<u32> = procs.iter().filter(|p| !exe.is_empty() && p.path == exe).map(|p| p.pid).collect();
    set.retain(|pid, name| {
        let allowed = !bystander(name) && !is_helper(Path::new(name));
        let old = kind == Match::Own && at_launch.contains(pid) && !exact.contains(pid) && seen.get(pid) != Some(name);
        allowed && !old
    });
    set
}

/// A window that may be a game Vela cannot recognise any other way: new, not
/// the shell's or a browser's, and covering the whole screen.
fn adoptable(pid: u32, at_launch: &HashSet<u32>, procs: &[Proc], fullscreen: bool) -> bool {
    !at_launch.contains(&pid)
        && fullscreen
        && procs.iter().find(|p| p.pid == pid).is_some_and(|p| !bystander(&p.name) && !is_helper(Path::new(&p.name)))
}

/// True when no window of the game is left: Vela can come up at once, before
/// the run is even over. `window` is this tick's window of the game's own
/// processes, so a game that just replaced its process and window does not
/// look gone; `alive` says whether the window the run remembers still exists,
/// for when the list misses it for a moment.
fn last_window_gone(window: Option<&apps::OpenWindow>, alive: bool) -> bool {
    window.is_none() && !alive
}

pub fn watch(app: Arc<App>) {
    thread::spawn(move || {
        let mut processes = Processes::default();
        let mut tick = 0u32;
        let mut last = Instant::now();
        loop {
            thread::sleep(Duration::from_millis(700));
            tick += 1;
            let elapsed = last.elapsed().as_secs_f32();
            last = Instant::now();
            let current = app.run.lock().unwrap().clone();
            // A cancelled launch is watched at every tick, too.
            let watching = !app.cancelled.lock().unwrap().is_empty();
            if current.is_some() || watching || tick % 5 == 0 {
                processes.refresh();
            }
            match current {
                Some(run) => follow(&app, run, &processes, elapsed),
                None => {
                    // Nothing known is running: look now and then for games opened elsewhere.
                    if tick % 5 == 0 {
                        notice(&app, &processes);
                    }
                }
            }
            if watching {
                cancel_watch(&app, &processes);
            }
        }
    });
}

fn follow(app: &App, mut run: Run, processes: &Processes, elapsed: f32) {
    let Some(game) = app.game(&run.id) else {
        app.end(&run, None);
        return;
    };
    let procs = processes.procs();
    let set = game_procs(&procs, &game, Match::of(&game, run.external), std::process::id(), &run.at_launch, &run.names);
    let windows = apps::windows();
    let window = if set.is_empty() { None } else { windows.iter().find(|w| set.contains_key(&w.pid)) };
    match run.phase {
        Phase::Launching => {
            if let Some(window) = window {
                run.begin(window.hwnd, set);
                if app.replace_run(&run) {
                    app.game_visible();
                }
            } else if !set.is_empty() {
                // The launcher may close before the game opens its window.
                run.remember(set);
                if run.since.elapsed() > Duration::from_secs(900) {
                    app.end(&run, None);
                } else {
                    app.replace_run(&run);
                }
            } else if game.source == "custom" {
                if let Some(w) = windows.iter().find(|w| adoptable(w.pid, &run.at_launch, &procs, apps::is_fullscreen(w.hwnd))) {
                    if run.adopting == Some(w.hwnd) {
                        // Full screen two ticks in a row: this is the game.
                        let name = procs.iter().find(|p| p.pid == w.pid).map(|p| p.name.clone()).unwrap_or_default();
                        run.begin(w.hwnd, HashMap::from([(w.pid, name)]));
                        if app.replace_run(&run) {
                            app.game_visible();
                        }
                    } else {
                        // Watch it for a second tick before taking it.
                        run.adopting = Some(w.hwnd);
                        app.replace_run(&run);
                    }
                } else {
                    run.adopting = None;
                    if run.since.elapsed() > Duration::from_secs(900) {
                        app.end(&run, None);
                    } else {
                        app.replace_run(&run);
                    }
                }
            } else if run.since.elapsed() > Duration::from_secs(900) {
                app.end(&run, None);
            }
        }
        Phase::Running => {
            // Come up as soon as the game's last window is gone, not seconds
            // later at the end of the run. If it comes back after that, it
            // gets the stage again.
            if !run.shown && !run.external && !app.in_front() && last_window_gone(window, apps::alive(run.window)) {
                run.shown = true;
                app.show("shell");
            }
            if set.is_empty() {
                run.missing += 1;
                // Some games restart themselves: wait a little before calling it over.
                if run.missing >= 4 {
                    app.end(&run, Some(Session { id: run.id.clone(), start: run.started, secs: run.secs }));
                    return;
                }
            } else {
                run.missing = 0;
                // A long gap means the PC was asleep.
                app.add_time(&mut run, if elapsed < 10.0 { elapsed } else { 0.0 });
                run.window = window.map(|w| w.hwnd).unwrap_or(run.window);
                run.remember(set);
                // It came back after we had come up early: hand it the stage again.
                if run.shown && window.is_some() {
                    run.shown = false;
                    if app.replace_run(&run) {
                        app.game_visible();
                    }
                    return;
                }
            }
            app.replace_run(&run);
        }
    }
}

/// Looks for games started outside Vela.
fn notice(app: &App, processes: &Processes) {
    let games = app.games.lock().unwrap().clone();
    // A cancelled launch is being watched: leave it alone here.
    let skipped: Vec<String> = app.cancelled.lock().unwrap().iter().map(|c| c.run.id.clone()).collect();
    let procs = processes.procs();
    let windows = apps::windows();
    for game in &games {
        if skipped.iter().any(|id| id == &game.id) {
            continue;
        }
        let set = game_procs(&procs, game, Match::of(game, true), std::process::id(), &HashSet::new(), &HashMap::new());
        if let Some(window) = windows.iter().find(|w| set.contains_key(&w.pid)) {
            let mut run = Run::new(&game.id, Phase::Running, true);
            run.window = window.hwnd;
            run.pids = set.keys().copied().collect();
            run.names = set;
            let mut slot = app.run.lock().unwrap();
            if slot.is_none() {
                *slot = Some(run);
                drop(slot);
                app.send_run();
            }
            return;
        }
    }
}

/// Watches cancelled launches. A store may open the game anyway: ask it to
/// close, take it back if it will not, forget it when it is gone.
fn cancel_watch(app: &App, processes: &Processes) {
    let list: Vec<Cancelled> = app.cancelled.lock().unwrap().clone();
    let seen: HashSet<u64> = list.iter().map(|c| c.serial).collect();
    let vela = std::process::id();
    let mut keep: Vec<Cancelled> = vec![];
    for mut c in list {
        let Some(game) = app.game(&c.run.id) else { continue };
        let procs = processes.procs();
        let set = game_procs(&procs, &game, Match::of(&game, false), vela, &c.run.at_launch, &c.run.names);
        c.run.pids = set.keys().copied().collect();
        c.run.names = set;
        let windows: Vec<apps::OpenWindow> = apps::windows().into_iter().filter(|w| c.run.pids.contains(&w.pid)).collect();
        if c.run.pids.is_empty() {
            // It closed when asked. One that came and went without a window is
            // probably a store restarting it, so keep looking.
            if c.window.is_some() {
                take_front(app, c.front);
                continue;
            }
        } else if !windows.is_empty() {
            // It opened: close it, gently and again.
            if c.window.is_none() {
                c.window = Some(Instant::now());
            }
            if c.asked.is_none_or(|t| t.elapsed() >= Duration::from_secs(2)) {
                for w in &windows {
                    apps::close_window(w.hwnd);
                }
                c.asked = Some(Instant::now());
            }
            // Ten seconds of refusing: it is a run again, so the menu can close it.
            if c.window.is_some_and(|t| t.elapsed() >= Duration::from_secs(10)) {
                if app.run.lock().unwrap().is_none() {
                    let mut run = c.run.clone();
                    run.phase = Phase::Running;
                    run.external = false;
                    run.started = store::now();
                    run.window = windows[0].hwnd;
                    run.adopting = None;
                    run.missing = 0;
                    *app.run.lock().unwrap() = Some(run);
                    app.send_run();
                }
                // Another game is already running: leave it for `notice` to find.
                continue;
            }
        }
        // A launch that never wakes up is watched for two minutes, no more.
        if c.since.elapsed() >= Duration::from_secs(120) {
            continue;
        }
        keep.push(c);
    }
    let mut slot = app.cancelled.lock().unwrap();
    reconcile(&mut slot, &seen, keep);
}

/// Applies a watch snapshot without undoing removals or losing new cancellations.
fn reconcile(list: &mut Vec<Cancelled>, seen: &HashSet<u64>, updates: Vec<Cancelled>) {
    let mut updates: HashMap<u64, Cancelled> = updates.into_iter().map(|c| (c.serial, c)).collect();
    let mut next = Vec::with_capacity(list.len());
    for current in list.drain(..) {
        if let Some(update) = updates.remove(&current.serial) {
            next.push(update);
        } else if !seen.contains(&current.serial) {
            // Added while this snapshot was being watched.
            next.push(current);
        }
    }
    *list = next;
}

/// The cancelled game is gone: if the player was on Vela, Vela takes the front
/// back.
fn take_front(app: &App, was: bool) {
    if was && app.main.get() != 0 && app.visible() {
        apps::focus(app.main.get());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arguments_become_one_line_windows_reads_back() {
        let line = |args: &[&str]| command_line(&args.iter().map(|a| a.to_string()).collect::<Vec<_>>());
        assert_eq!(line(&["-a", "b c", ""]), r#"-a "b c" """#);
        // Battle.net wants the quotes inside the option.
        assert_eq!(line(&["--exec=launch Pro"]), r#"--exec="launch Pro""#);
        assert_eq!(line(&[r#"say "hi""#, r"C:\My Games\"]), r#""say \"hi\"" "C:\My Games\\""#);
        assert_eq!(line(&[]), "");
    }

    fn proc(pid: u32, parent: u32, path: &str) -> Proc {
        let name = Path::new(path).file_name().map(|n| n.to_string_lossy().into_owned().to_lowercase()).unwrap_or_default();
        Proc { pid, parent, path: path.into(), name }
    }

    fn pids(set: &HashMap<u32, String>) -> Vec<u32> {
        let mut pids: Vec<u32> = set.keys().copied().collect();
        pids.sort();
        pids
    }

    #[test]
    fn knows_which_process_is_the_game() {
        let game = Game { dir: r"C:\Games\Cave Crawlers".into(), ..Default::default() };
        assert!(belongs(r"c:\games\cave crawlers\bin\cave.exe", &game));
        assert!(!belongs(r"c:\games\cave crawlers 2\cave.exe", &game));
        assert!(!belongs(r"c:\games\cave crawlers\unitycrashhandler64.exe", &game));
        let single = Game { exe: r"D:\Tools\play.exe".into(), ..Default::default() };
        assert!(belongs(r"d:\tools\play.exe", &single));
        assert!(!belongs(r"d:\tools\other.exe", &single));
        assert!(!belongs("", &single));
    }

    #[test]
    fn a_drive_is_not_a_game_folder() {
        let game = Game { dir: r"C:\".into(), ..Default::default() };
        assert!(!belongs(r"c:\windows\explorer.exe", &game));
    }

    #[test]
    fn a_store_game_owns_its_whole_folder() {
        let game = Game { id: "steam:1".into(), source: "steam".into(), dir: r"C:\Games\His".into(), ..Default::default() };
        // Even what was already running when Vela looked counts, as before.
        let at: HashSet<u32> = [5].into();
        let procs = [proc(5, 1, r"c:\games\his\game.exe"), proc(6, 1, r"c:\games\his\bin\tool.exe")];
        let set = game_procs(&procs, &game, Match::of(&game, false), 1, &at, &HashMap::new());
        assert_eq!(pids(&set), vec![5, 6]);
    }

    #[test]
    fn a_child_survives_its_launcher() {
        // A game Vela knows only by watching: the launcher opens it.
        let game = Game { id: "custom:x".into(), source: "custom".into(), ..Default::default() };
        let (vela, at, none) = (1, HashSet::new(), HashMap::new());
        let opening = [proc(10, vela, r"c:\tools\fl\front.exe"), proc(11, 10, r"c:\tools\fl\game.exe")];
        let seen = game_procs(&opening, &game, Match::Own, vela, &at, &none);
        assert_eq!(pids(&seen), vec![10, 11]);
        // The launcher closed: the game is still known.
        let later = [proc(11, 7, r"c:\tools\fl\game.exe")];
        let still = game_procs(&later, &game, Match::Own, vela, &at, &seen);
        assert_eq!(pids(&still), vec![11]);
    }

    #[test]
    fn a_launch_without_a_window_remembers_its_game() {
        let game = Game { id: "custom:x".into(), source: "custom".into(), ..Default::default() };
        let (vela, at, none) = (1, HashSet::new(), HashMap::new());
        let opening = [proc(10, vela, r"c:\tools\fl\front.exe"), proc(11, 10, r"c:\tools\fl\game.exe")];
        let mut run = Run::new(&game.id, Phase::Launching, false);
        run.remember(game_procs(&opening, &game, Match::Own, vela, &at, &none));
        assert_eq!(run.phase, Phase::Launching);
        assert_eq!(run.window, 0);
        assert_eq!(pids(&run.names), vec![10, 11]);

        // The launcher closes before any window appears: the child is still known.
        let later = [proc(11, 7, r"c:\tools\fl\game.exe")];
        let still = game_procs(&later, &game, Match::Own, vela, &at, &run.names);
        assert_eq!(pids(&still), vec![11]);
        run.begin(77, still);
        assert_eq!(run.phase, Phase::Running);
        assert_eq!(run.window, 77);
        assert_eq!(pids(&run.names), vec![11]);
    }

    #[test]
    fn a_neighbour_that_was_already_open_stays_out() {
        let game = Game { source: "custom".into(), dir: r"C:\Games\My".into(), ..Default::default() };
        let at: HashSet<u32> = [5].into();
        let procs = [proc(5, 2, r"c:\games\my\other.exe"), proc(10, 1, r"c:\games\my\game.exe")];
        let set = game_procs(&procs, &game, Match::Own, 1, &at, &HashMap::new());
        assert_eq!(pids(&set), vec![10]);
    }

    #[test]
    fn a_browser_the_game_opens_is_not_the_game() {
        let game = Game { source: "custom".into(), exe: r"C:\Games\My\game.exe".into(), ..Default::default() };
        let procs = [
            proc(10, 1, r"c:\games\my\game.exe"),
            proc(12, 10, r"c:\program files\browser\msedge.exe"),
            proc(13, 10, r"c:\games\my\unitycrashhandler64.exe"),
        ];
        let set = game_procs(&procs, &game, Match::Own, 1, &HashSet::new(), &HashMap::new());
        assert_eq!(pids(&set), vec![10]);
    }

    #[test]
    fn a_browsers_children_are_not_the_game_either() {
        let game = Game { source: "custom".into(), exe: r"C:\Games\My\game.exe".into(), ..Default::default() };
        let procs = [
            proc(10, 1, r"c:\games\my\game.exe"),
            proc(12, 10, r"c:\program files\browser\msedge.exe"),
            proc(13, 12, r"c:\program files\browser\helper.exe"),
        ];
        let set = game_procs(&procs, &game, Match::Own, 1, &HashSet::new(), &HashMap::new());
        assert_eq!(pids(&set), vec![10]);
    }

    #[test]
    fn an_exact_program_already_open_still_counts() {
        let game = Game { source: "custom".into(), exe: r"C:\Games\My\game.exe".into(), dir: r"C:\Games\My".into(), ..Default::default() };
        let at: HashSet<u32> = [10, 11].into();
        let procs = [proc(10, 2, r"c:\games\my\game.exe"), proc(11, 2, r"c:\games\my\other.exe")];
        let set = game_procs(&procs, &game, Match::Own, 1, &at, &HashMap::new());
        assert_eq!(pids(&set), vec![10]);
    }

    #[test]
    fn a_seen_game_survives_an_unreadable_path() {
        let game = Game { source: "custom".into(), exe: r"C:\Games\My\game.exe".into(), ..Default::default() };
        let seen = HashMap::from([(10u32, "game.exe".to_string())]);
        let procs = [Proc { pid: 10, parent: 2, path: String::new(), name: "game.exe".into() }];
        let set = game_procs(&procs, &game, Match::Own, 1, &HashSet::new(), &seen);
        assert_eq!(pids(&set), vec![10]);
    }

    #[test]
    fn adoption_needs_a_new_non_helper_fullscreen_process() {
        let procs = [proc(10, 1, r"c:\games\my\game.exe"), proc(11, 1, r"c:\windows\system32\msedgewebview2.exe")];
        assert!(adoptable(10, &HashSet::new(), &procs, true));
        assert!(!adoptable(10, &HashSet::from([10]), &procs, true));
        assert!(!adoptable(10, &HashSet::new(), &procs, false));
        assert!(!adoptable(11, &HashSet::new(), &procs, true));
        assert!(!adoptable(12, &HashSet::new(), &procs, true));
    }

    #[test]
    fn vela_comes_up_when_the_games_last_window_closes() {
        let window = apps::OpenWindow { hwnd: 1, title: String::new(), exe: String::new(), pid: 7 };
        // A window of the game is still on screen.
        assert!(!last_window_gone(Some(&window), false));
        // The list can miss it for a moment: it still exists.
        assert!(!last_window_gone(None, true));
        // Gone from the screen and from Windows.
        assert!(last_window_gone(None, false));
    }

    #[test]
    fn a_game_that_replaced_itself_does_not_look_gone() {
        // A new process with a new window, all within one tick: the run still
        // remembers the old ones, but the game is right there on screen.
        let window = apps::OpenWindow { hwnd: 5, title: String::new(), exe: String::new(), pid: 9 };
        assert!(!last_window_gone(Some(&window), false));
    }

    #[test]
    fn a_store_client_already_busy_is_left_alone() {
        // The shortcut opens a store client that was already running another game.
        let game = Game { source: "custom".into(), exe: r"C:\Program Files (x86)\Steam\steam.exe".into(), ..Default::default() };
        let at: HashSet<u32> = [20, 30].into();
        let procs = [
            proc(20, 2, r"c:\program files (x86)\steam\steam.exe"),
            proc(30, 20, r"c:\games\other\gamea.exe"),
            proc(40, 20, r"c:\games\mine\gameb.exe"),
        ];
        let set = game_procs(&procs, &game, Match::Own, 1, &at, &HashMap::new());
        assert_eq!(pids(&set), vec![40]);
    }

    #[test]
    fn an_old_games_new_children_stay_out() {
        let game = Game { source: "custom".into(), exe: r"C:\Program Files (x86)\Steam\steam.exe".into(), ..Default::default() };
        let at: HashSet<u32> = [20, 30].into();
        let procs = [
            proc(20, 2, r"c:\program files (x86)\steam\steam.exe"),
            proc(30, 20, r"c:\games\other\gamea.exe"),
            proc(31, 30, r"c:\games\other\new-child.exe"),
            proc(40, 20, r"c:\games\mine\gameb.exe"),
        ];
        let set = game_procs(&procs, &game, Match::Own, 1, &at, &HashMap::new());
        assert_eq!(pids(&set), vec![40]);
    }

    #[test]
    fn a_reused_pid_is_not_the_game() {
        let game = Game { source: "custom".into(), exe: r"C:\Games\My\game.exe".into(), ..Default::default() };
        // The game closed; the system gave its pid to a word processor.
        let seen = HashMap::from([(100u32, "game.exe".to_string())]);
        let procs = [proc(100, 2, r"c:\office\winword.exe")];
        let set = game_procs(&procs, &game, Match::Own, 1, &HashSet::new(), &seen);
        assert!(set.is_empty());
    }

    #[test]
    fn an_outside_game_is_its_program_and_its_children() {
        let game = Game { source: "custom".into(), exe: r"C:\Tools\play.exe".into(), dir: r"C:\Tools".into(), ..Default::default() };
        let procs = [
            proc(7, 2, r"c:\tools\play.exe"),
            proc(8, 7, r"c:\tools\side.exe"),
            // The same folder is never enough outside Vela: others may live there.
            proc(9, 2, r"c:\tools\unrelated.exe"),
        ];
        let set = game_procs(&procs, &game, Match::Outside, 1, &HashSet::new(), &HashMap::new());
        assert_eq!(pids(&set), vec![7, 8]);
    }

    #[test]
    fn a_store_game_is_the_new_process_in_its_package() {
        let game = Game { source: "custom".into(), dir: r"C:\Program Files\WindowsApps\One.Pkg".into(), ..Default::default() };
        let at: HashSet<u32> = [3].into();
        let procs = [
            proc(3, 1, r"c:\program files\windowsapps\one.pkg\app1.exe"),
            proc(4, 1, r"c:\program files\windowsapps\one.pkg\app2.exe"),
        ];
        let set = game_procs(&procs, &game, Match::Own, 1, &at, &HashMap::new());
        assert_eq!(pids(&set), vec![4]);
    }

    fn cancelled(serial: u64) -> Cancelled {
        let mut cancelled = Cancelled::new(Run::new("custom:x", Phase::Launching, false), false);
        cancelled.serial = serial;
        cancelled
    }

    #[test]
    fn cancelled_updates_preserve_removals_and_additions() {
        let removed = cancelled(1);
        let kept = cancelled(2);
        let added = cancelled(3);
        let mut current = vec![kept, added];
        let mut updated = cancelled(2);
        updated.window = Some(Instant::now());

        reconcile(&mut current, &HashSet::from([1, 2]), vec![removed, updated]);

        assert_eq!(current.iter().map(|c| c.serial).collect::<Vec<u64>>(), vec![2, 3]);
        assert!(current[0].window.is_some());
    }

    #[test]
    fn browsers_and_clients_are_never_the_game() {
        for name in ["explorer.exe", "msedgewebview2.exe", "msedge.exe", "steam.exe", "steamwebhelper.exe", "battle.net.exe", "conhost.exe"] {
            assert!(bystander(name), "{name}");
        }
        assert!(!bystander("mygame.exe"));
    }
}
