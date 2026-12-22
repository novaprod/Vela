#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Vela: a console home screen for Windows.
//!
//! The interface is a web page (see `../src`). This side finds games, starts
//! them, reads the controller and talks to Windows.

mod apps;
mod focus;
mod hotkey;
mod input;
mod library;
mod pad;
mod session;
mod store;
mod system;

use library::{art, normal, Game, Launch, Launcher};
use pad::Route;
use serde::Serialize;
use session::{Phase, Run};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        Arc, Mutex, OnceLock,
    },
    thread,
    time::{Duration, Instant},
};
use store::{Meta, Metas, Session, Settings};
use tauri::{
    http::{header, Response, StatusCode},
    webview::Color, AppHandle, Emitter, Manager, RunEvent, State, Url, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent,
};
use tauri_plugin_dialog::DialogExt;

/// Shared by every window: WebView2 refuses windows with different options.
const BROWSER_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --autoplay-policy=no-user-gesture-required";
const TV_AGENT: &str = "Mozilla/5.0 (Web0S; Linux/SmartTV) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36 WebAppManager";
const TV_SCRIPT: &str = include_str!("tv.js");
/// Hides the cursor on a key, shows it on a mouse move; shared by the two below.
const CURSOR_SCRIPT: &str = include_str!("cursor.js");
/// Lets the arrows walk a normal web page, given only to apps with `tv` false.
const WEB_SCRIPT: &str = include_str!("web.js");
/// Lean-back layers for sites with no TV page of their own, run after `web.js`.
const NETFLIX_SCRIPT: &str = include_str!("web-netflix.js");
const SPOTIFY_SCRIPT: &str = include_str!("web-spotify.js");
const TWITCH_SCRIPT: &str = include_str!("web-twitch.js");

/// (id, address, works with arrow keys alone)
const WEB_APPS: &[(&str, &str, bool)] = &[
    ("youtube", "https://www.youtube.com/tv", true),
    ("netflix", "https://www.netflix.com/browse", false),
    ("twitch", "https://www.twitch.tv/", false),
    ("spotify", "https://open.spotify.com/", false),
    ("primevideo", "https://www.primevideo.com/", false),
    ("disneyplus", "https://www.disneyplus.com/", false),
    ("crunchyroll", "https://www.crunchyroll.com/", false),
    ("geforcenow", "https://play.geforcenow.com/", false),
    ("xboxcloud", "https://www.xbox.com/play", false),
];

const CLEAR: Color = Color(0, 0, 0, 0);
/// A lean-back page starts dark, so nothing ever flashes white before it.
const NIGHT: Color = Color(0, 0, 0, 255);

type Shared<'a> = State<'a, Arc<App>>;

struct FrontCache {
    facts: apps::WindowFacts,
    at: std::time::Instant,
}

pub struct App {
    handle: OnceLock<AppHandle>,
    data: PathBuf,
    settings: Mutex<Settings>,
    games: Mutex<Vec<Game>>,
    launchers: Mutex<Vec<Launcher>>,
    metas: Mutex<Metas>,
    sessions: Mutex<Vec<Session>>,
    run: Mutex<Option<Run>>,
    /// Launches the player cancelled, which a store may still carry out.
    cancelled: Mutex<Vec<session::Cancelled>>,
    /// One change to custom.json at a time, so writes cannot lose each other.
    custom: Mutex<()>,
    fraction: Mutex<f32>,
    /// Pictures the interface is allowed to load, by the name in their address.
    pictures: Mutex<HashMap<String, Picture>>,
    /// The newest search for covers; older ones stop by themselves.
    asking: AtomicU64,
    pub pad: Mutex<pad::Info>,
    pub pad_seen: AtomicU64,
    main: apps::Handle,
    media: apps::Handle,
    media_tv: AtomicBool,
    keyboard: AtomicBool,
    /// The player opened a Windows app from Vela: the pad drives the mouse.
    assist: AtomicBool,
    /// The controller test is open: the raw state is sent to it.
    pad_stream: AtomicBool,
    /// Vela opened something in Windows: come back when the player closes it.
    opened: Mutex<Option<apps::Opened>>,
    /// Openings so far. It never starts again, so an old watcher cannot take
    /// a new opening for its own.
    openings: AtomicU64,
    /// The page has said that the full screen is completely drawn.
    shown: AtomicBool,
    /// Only the latest unanswered request may hide the window.
    leaving: Mutex<Option<Instant>>,
    /// The window the overlay was opened over.
    behind: apps::Handle,
    front: Mutex<FrontCache>,
    /// No input is sent until Vela is opened again.
    background: AtomicBool,
    /// The main window was last opened as a menu over something else.
    overlay: AtomicBool,
    scanning: AtomicBool,
    quitting: AtomicBool,
}

#[derive(Clone)]
enum Picture {
    File(PathBuf),
    /// Icon of a Start menu app, made the first time it is shown.
    AppIcon(String),
}

#[derive(Serialize)]
struct GameView {
    id: String,
    title: String,
    source: String,
    cover: String,
    hero: String,
    logo: String,
    wide: String,
    icon: String,
    color: String,
    favorite: bool,
    pin: u32,
    order: u32,
    hidden: bool,
    minutes: u64,
    last: u64,
    used: u64,
    sessions: usize,
    /// The app it was made from, or nothing.
    app: String,
    /// The cover is one the player chose.
    own: bool,
    /// False when the game is owned but not installed on this PC.
    installed: bool,
}

#[derive(Serialize)]
struct Boot {
    settings: Settings,
    locale: String,
    version: &'static str,
    mode: &'static str,
    games: Vec<GameView>,
    launchers: Vec<Launcher>,
    run: Option<Run>,
    pad: pad::Info,
}

/// Saved choices go by game id, or by the program's file name without its
/// folder in lower case, so updates and moves keep them.
fn pad_mouse_key(file: &str, game: Option<&str>) -> Option<String> {
    if let Some(id) = game.filter(|id| !id.is_empty()) {
        return Some(id.to_string());
    }
    let name = file.rsplit(|c| c == '/' || c == '\\').next().unwrap_or("").trim();
    (!name.is_empty()).then(|| name.to_lowercase())
}

/// A saved choice wins when there is one; None keeps the automatic rule.
fn pad_mouse_choice(choices: &HashMap<String, bool>, file: &str, game: Option<&str>) -> Option<bool> {
    choices.get(&pad_mouse_key(file, game)?).copied()
}

impl App {
    fn new() -> Self {
        let data = store::data_dir();
        let read = |name: &str| data.join(name);
        Self {
            handle: OnceLock::new(),
            settings: Mutex::new(store::read_json(&read("settings.json")).map(store::Settings::renewed).unwrap_or_default()),
            games: Mutex::new(store::read_json(&read("library.json")).unwrap_or_default()),
            launchers: Default::default(),
            metas: Mutex::new(store::read_json(&read("games.json")).unwrap_or_default()),
            sessions: Mutex::new(store::read_json(&read("sessions.json")).unwrap_or_default()),
            run: Default::default(),
            cancelled: Default::default(),
            custom: Default::default(),
            fraction: Default::default(),
            pictures: Default::default(),
            asking: Default::default(),
            pad: Default::default(),
            pad_seen: Default::default(),
            main: Default::default(),
            media: Default::default(),
            media_tv: Default::default(),
            keyboard: Default::default(),
            assist: Default::default(),
            pad_stream: Default::default(),
            opened: Default::default(),
            openings: Default::default(),
            shown: Default::default(),
            leaving: Default::default(),
            behind: Default::default(),
            front: Mutex::new(FrontCache { facts: Default::default(), at: std::time::Instant::now() }),
            background: AtomicBool::new(true),
            overlay: Default::default(),
            scanning: Default::default(),
            quitting: Default::default(),
            data,
        }
    }

    fn handle(&self) -> &AppHandle {
        self.handle.get().expect("set at start")
    }

    pub fn emit<T: Serialize + Clone>(&self, event: &str, value: &T) {
        let _ = self.handle().emit(event, value.clone());
    }

    pub fn emit_to<T: Serialize + Clone>(&self, window: &str, event: &str, value: &T) {
        let _ = self.handle().emit_to(window, event, value.clone());
    }

    fn game(&self, id: &str) -> Option<Game> {
        self.games.lock().unwrap().iter().find(|g| g.id == id).cloned()
    }

    // ---- what the interface sees ------------------------------------------------

    fn picture(&self, path: &str) -> String {
        if path.is_empty() {
            return String::new();
        }
        let key = art::name_for(path);
        self.pictures.lock().unwrap().insert(key.clone(), Picture::File(PathBuf::from(path)));
        format!("http://art.localhost/{key}")
    }

    fn view(&self, g: &Game) -> GameView {
        let meta = self.metas.lock().unwrap().get(&g.id).cloned().unwrap_or_default();
        let own = !meta.cover.is_empty() && Path::new(&meta.cover).is_file();
        let sessions = self.sessions.lock().unwrap();
        let played = sessions.iter().filter(|s| s.id == g.id);
        let (count, secs, last) = played.fold((0, 0, 0), |(n, secs, last), s| (n + 1, secs + s.secs, last.max(s.start + s.secs)));
        GameView {
            id: g.id.clone(),
            title: g.title.clone(),
            source: g.source.clone(),
            cover: self.picture(if own { &meta.cover } else { &g.art.cover }),
            hero: self.picture(&g.art.hero),
            logo: self.picture(&g.art.logo),
            wide: self.picture(&g.art.wide),
            icon: self.picture(&g.art.icon),
            color: if own && g.art.hero.is_empty() && !meta.color.is_empty() { meta.color.clone() } else { g.color.clone() },
            favorite: meta.favorite,
            hidden: meta.hidden,
            pin: meta.pin,
            order: meta.order,
            // The launcher counts the same hours too, so take the larger number.
            minutes: g.launcher_minutes.max(secs / 60),
            last: g.launcher_last.max(last),
            used: g.used,
            sessions: count,
            app: g.launch.app().into(),
            own,
            installed: g.installed,
        }
    }

    fn views(&self) -> Vec<GameView> {
        self.games.lock().unwrap().clone().iter().map(|g| self.view(g)).collect()
    }

    // ---- library ------------------------------------------------------------------

    fn scan(self: &Arc<Self>) {
        if self.scanning.swap(true, Ordering::SeqCst) {
            return;
        }
        let app = self.clone();
        thread::spawn(move || {
            let settings = app.settings.lock().unwrap().clone();
            let known: HashMap<String, Game> = app.games.lock().unwrap().iter().map(|g| (g.id.clone(), g.clone())).collect();
            let (mut games, launchers) = library::scan(&settings.disabled_sources, |launcher, _| app.emit("scan-step", launcher));
            // Old entries may point at a shortcut without saying what it opens.
            let _ = app.edit_custom(repair);
            games.extend(library::custom(&app.data.join("custom.json")));
            games.sort_by_key(|g| g.title.to_lowercase());
            for game in &mut games {
                // Keep pictures found last time, so the screen does not flicker.
                if let Some(old) = known.get(&game.id) {
                    for (new, old) in [
                        (&mut game.art.cover, &old.art.cover),
                        (&mut game.art.hero, &old.art.hero),
                        (&mut game.art.logo, &old.art.logo),
                        (&mut game.art.wide, &old.art.wide),
                        (&mut game.art.icon, &old.art.icon),
                    ] {
                        if (new.is_empty() || new.starts_with("https://")) && Path::new(old).is_file() {
                            *new = old.clone();
                        }
                    }
                    game.color = old.color.clone();
                }
                if game.app && art::drop_web(&mut game.art) {
                    // Its colour comes from its own icon, not from the picture that went.
                    game.color.clear();
                }
            }
            *app.games.lock().unwrap() = games.clone();
            *app.launchers.lock().unwrap() = launchers.clone();
            app.emit("library", &serde_json::json!({ "games": app.views(), "launchers": launchers, "done": false }));

            let cache = art::cache_dir(&app.data);
            let queue = Mutex::new(games);
            thread::scope(|s| {
                for _ in 0..4 {
                    s.spawn(|| loop {
                        let Some(mut game) = queue.lock().unwrap().pop() else { break };
                        if art::complete(&mut game, &cache, settings.online_art) {
                            if let Some(slot) = app.games.lock().unwrap().iter_mut().find(|g| g.id == game.id) {
                                *slot = game.clone();
                            }
                            app.emit("game", &serde_json::to_value(app.view(&game)).unwrap_or_default());
                        }
                    });
                }
            });
            let _ = store::write_json(&app.data.join("library.json"), &*app.games.lock().unwrap());
            app.scanning.store(false, Ordering::SeqCst);
            app.emit("library", &serde_json::json!({ "games": app.views(), "launchers": launchers, "done": true }));
        });
    }

    // ---- playing --------------------------------------------------------------------

    fn send_run(&self) {
        let run = self.run.lock().unwrap().clone();
        self.emit("run", &run);
    }

    /// Stores new facts about the running game, unless the player moved on meanwhile.
    fn replace_run(&self, run: &Run) -> bool {
        let mut slot = self.run.lock().unwrap();
        let same = slot.as_ref().is_some_and(|r| r.id == run.id);
        if same {
            *slot = Some(run.clone());
        }
        same
    }

    fn add_time(&self, run: &mut Run, secs: f32) {
        let mut rest = self.fraction.lock().unwrap();
        *rest += secs;
        let whole = rest.trunc();
        *rest -= whole;
        let before = run.secs / 60;
        run.secs += whole as u64;
        if run.secs / 60 != before {
            // Save every minute: a crash or a power cut loses very little.
            self.save_session(&Session { id: run.id.clone(), start: run.started, secs: run.secs });
        }
    }

    fn save_session(&self, session: &Session) {
        let mut list = self.sessions.lock().unwrap();
        match list.iter_mut().find(|s| s.id == session.id && s.start == session.start) {
            Some(slot) => *slot = session.clone(),
            None => list.push(session.clone()),
        }
        let _ = store::write_json(&self.data.join("sessions.json"), &*list);
    }

    /// The game has a window: let it take the stage.
    fn game_visible(&self) {
        self.assist.store(false, Ordering::Relaxed);
        self.send_run();
        // Resume gives the game focus after the last frame.
        self.emit_to("main", "leave", &"resume");
    }

    /// Ends the run if it is still the one the caller saw, and saves what it
    /// played. Two threads can see the same game end; only one may finish it.
    fn end(&self, old: &Run, session: Option<Session>) {
        let run = {
            let mut slot = self.run.lock().unwrap();
            let same = slot.as_ref().is_some_and(|r| r.id == old.id && r.started == old.started);
            if same { slot.take() } else { None }
        };
        let Some(run) = run else { return };
        if let Some(s) = session.filter(|s| s.secs >= 10) {
            self.save_session(&s);
        }
        self.send_run();
        if let Some(game) = self.game(&run.id) {
            self.emit("game", &serde_json::to_value(self.view(&game)).unwrap_or_default());
        }
        if !run.external {
            self.show("shell");
        }
    }

    /// Reads custom.json, lets the caller change it and saves it back when
    /// something changed. One change at a time, so writes cannot lose each other.
    fn edit_custom(&self, change: impl FnOnce(&mut Vec<Game>) -> bool) -> Result<bool, String> {
        let _guard = self.custom.lock().unwrap();
        let file = self.data.join("custom.json");
        let mut list = library::custom(&file);
        if !change(&mut list) {
            return Ok(false);
        }
        store::write_json(&file, &list).map_err(|e| e.to_string())?;
        Ok(true)
    }

    /// Remembers the cover the player chose, or goes back to the original when empty.
    fn set_cover(&self, id: &str, cover: String) -> Result<(), String> {
        let game = self.game(id).ok_or("missing")?;
        let color = if cover.is_empty() { String::new() } else { art::main_color(Path::new(&cover)).unwrap_or_default() };
        let old = {
            let mut metas = self.metas.lock().unwrap();
            let meta = metas.entry(id.to_string()).or_default();
            let old = std::mem::replace(&mut meta.cover, cover.clone());
            meta.color = color;
            metas.retain(|_, m| !m.plain());
            store::write_json(&self.data.join("games.json"), &*metas).map_err(|e| e.to_string())?;
            old
        };
        // A copy made only for this game is of no use to anyone any more.
        let file = Path::new(&old);
        let copy = file.parent() == Some(art::cache_dir(&self.data).as_path()) && file.file_name().is_some_and(|n| n.to_string_lossy().starts_with("own-"));
        if copy && old != cover {
            let _ = std::fs::remove_file(file);
        }
        self.emit("game", &serde_json::to_value(self.view(&game)).unwrap_or_default());
        Ok(())
    }

    /// An app among the games was opened: it moves to the front, like a game just played.
    fn used(&self, id: &str) {
        let now = store::now();
        let touch = |list: &mut Vec<Game>| marked(list, id, now);
        if self.edit_custom(touch).unwrap_or(false) {
            touch(&mut self.games.lock().unwrap());
            self.emit("library", &serde_json::json!({ "games": self.views(), "launchers": *self.launchers.lock().unwrap(), "done": !self.scanning.load(Ordering::SeqCst) }));
        }
    }

    // ---- windows ----------------------------------------------------------------------

    fn window(&self, label: &str) -> Option<WebviewWindow> {
        self.handle().get_webview_window(label)
    }

    /// Opens or brings back Vela, full screen ("shell") or as a menu over the game ("overlay").
    fn show(&self, mode: &'static str) {
        self.close_keyboard();
        if mode == "overlay" {
            self.remember_behind();
        }
        self.background.store(false, Ordering::Relaxed);
        self.overlay.store(mode == "overlay", Ordering::Relaxed);
        *self.leaving.lock().unwrap() = None;
        let handle = self.handle().clone();
        let _ = handle.clone().run_on_main_thread(move || {
            let app = handle.state::<Arc<App>>();
            let existing = handle.get_webview_window("main");
            let ready = existing.is_some();
            let window = match existing {
                Some(w) => w,
                None => match build_main(&handle) {
                    Ok(w) => w,
                    Err(e) => {
                        eprintln!("window: {e}");
                        return;
                    }
                },
            };
            if let Ok(h) = window.hwnd() {
                app.main.set(h.0 as isize);
                if mode == "overlay" || !window.is_visible().unwrap_or(false) {
                    app.backdrop(true);
                }
                let _ = window.show();
                apps::set_topmost(h.0 as isize, mode == "overlay");
                apps::focus(h.0 as isize);
                let _ = window.set_focus();
                // A new page gets the mode from boot. Wake an existing one only
                // once WebView2 can paint again.
                if ready {
                    let _ = window.emit("mode", mode);
                }
            }
        });
    }

    fn backdrop(&self, clear: bool) {
        if let Some(w) = self.window("main") {
            apps::transparent(self.main.get(), clear);
            let color = if clear { CLEAR } else { Color(0, 0, 0, 255) };
            let _ = w.as_ref().set_background_color(Some(color));
        }
    }

    fn visible(&self) -> bool {
        self.window("main").is_some_and(|w| w.is_visible().unwrap_or(false))
    }

    fn in_front(&self) -> bool {
        // Windows can keep calling a hidden window the active one.
        self.main.get() != 0 && apps::foreground() == self.main.get() && self.visible()
    }

    /// Hides Vela and makes sure `next` really is in front afterwards. Hiding a
    /// window can give the focus away a moment later, so once is not enough.
    fn step_aside(&self, next: isize) -> bool {
        self.diary("si fa da parte");
        if let Some(main) = self.window("main") {
            let _ = main.hide();
        }
        *self.leaving.lock().unwrap() = None;
        let mut steady = 0;
        for _ in 0..10 {
            // Asking also waits for the hiding to be done.
            if self.visible() && steady > 0 {
                return false; // Home was pressed again.
            }
            if next == 0 {
                return true;
            }
            steady = if apps::foreground() == next { steady + 1 } else { 0 };
            if steady == 3 {
                return true;
            }
            apps::focus(next);
            thread::sleep(Duration::from_millis(40));
        }
        false
    }

    fn go_home(&self) {
        self.assist.store(false, Ordering::Relaxed);
        self.behind.set(0);
        if let Some(media) = self.window("media") {
            let _ = media.close();
        }
        self.show("shell");
    }

    /// `hand` is what pressed Home, "pad" or "key": the button symbols follow it.
    pub fn guide(&self, action: pad::Guide, hand: &str) {
        self.emit_to("main", "hand", &hand);
        *self.leaving.lock().unwrap() = None;
        let phase = self.run.lock().unwrap().as_ref().map(|r| r.phase);
        let playing = phase == Some(Phase::Running);
        let launching = phase == Some(Phase::Launching);
        match action {
            pad::Guide::Home => self.go_home(),
            pad::Guide::Menu if self.in_front() => self.emit_to("main", "guide", &()),
            pad::Guide::Menu if playing || self.media.get() != 0 || self.assist.load(Ordering::Relaxed) => self.show("overlay"),
            pad::Guide::Menu => {
                let facts = self.foreground();
                let front = self.front_kind(&facts);
                let outside = facts.window != 0 && facts.owner != std::process::id();
                if outside && (launching || (facts.fullscreen && front != pad::Front::Desktop)) {
                    self.show("overlay");
                } else {
                    self.show("shell");
                }
            }
        }
    }

    pub fn pad_connected(&self) {
        let wanted = self.settings.lock().unwrap().open_on_pad;
        if wanted && self.run.lock().unwrap().is_none() && (!self.visible() || self.leaving.lock().unwrap().is_some()) {
            self.show("shell");
        }
    }

    pub fn pad_lost(&self) {
        let wanted = self.settings.lock().unwrap().hide_on_pad_off;
        if wanted && self.run.lock().unwrap().is_none() && self.in_front() {
            self.request_leave("hide");
        }
    }

    /// The page may still be loading when Windows asks us to close.
    fn request_leave(&self, command: &'static str) {
        self.diary(command);
        let at = Instant::now();
        *self.leaving.lock().unwrap() = Some(at);
        self.emit_to("main", "leave", &command);
        let handle = self.handle().clone();
        thread::spawn(move || {
            thread::sleep(Duration::from_millis(600));
            let app = handle.state::<Arc<App>>();
            if *app.leaving.lock().unwrap() != Some(at) {
                return;
            }
            if command == "quit" {
                quit(app);
            } else {
                app.step_aside(0);
            }
        });
    }

    /// Window facts are only refreshed on a change or four times a second.
    fn foreground(&self) -> apps::WindowFacts {
        let mut cache = self.front.lock().unwrap();
        let window = apps::foreground();
        if cache.facts.window != window || cache.at.elapsed() >= Duration::from_millis(250) {
            cache.facts = apps::facts(window);
            cache.at = Instant::now();
        }
        cache.facts.clone()
    }

    /// Whether the window is one of Vela's own: the pad never walks or rings
    /// those, not even on its way to another program.
    pub fn ours(&self, window: isize) -> bool {
        window == self.main.get()
            || window == self.media.get()
            || (self.keyboard.load(Ordering::Relaxed)
                && self.window("keyboard").and_then(|w| w.hwnd().ok()).is_some_and(|h| h.0 as isize == window))
    }

    fn front_kind(&self, facts: &apps::WindowFacts) -> pad::Front {
        if facts.window == self.main.get() && self.visible() {
            pad::Front::Vela
        } else if facts.window == self.media.get() && facts.window != 0 {
            if self.media_tv.load(Ordering::Relaxed) { pad::Front::MediaTv } else { pad::Front::Media }
        } else if facts.owner == std::process::id() {
            if facts.window == self.main.get() { pad::Front::Other } else { pad::Front::FileDialog }
        } else if self.run.lock().unwrap().as_ref().is_some_and(|r| r.pids.contains(&facts.owner)) {
            pad::Front::Game
        } else if facts.desktop {
            pad::Front::Desktop
        } else if apps::is_browser(&facts.file) {
            pad::Front::Browser
        } else {
            pad::Front::Other
        }
    }

    fn route_window(&self, facts: &apps::WindowFacts) -> Route {
        let front = if self.keyboard.load(Ordering::Relaxed) { pad::Front::Keyboard } else { self.front_kind(facts) };
        let (game, launching) = {
            let run = self.run.lock().unwrap();
            let launching = run.as_ref().is_some_and(|r| r.phase == Phase::Launching);
            let game = run.as_ref().filter(|r| r.pids.contains(&facts.owner)).map(|r| r.id.clone());
            (game, launching)
        };
        let choice = pad_mouse_choice(&self.settings.lock().unwrap().pad_mouse, &facts.file, game.as_deref());
        pad::route(front, facts.fullscreen, launching, self.assist.load(Ordering::Relaxed), choice, self.background.load(Ordering::Relaxed))
    }

    fn remember_behind(&self) {
        let facts = self.foreground();
        let media = facts.window != 0 && facts.window == self.media.get();
        if facts.window != 0 && facts.window != self.main.get() && (facts.owner != std::process::id() || media) {
            self.behind.set(facts.window);
        } else {
            self.behind.set(0);
        }
    }

    pub fn route(&self) -> Route {
        self.route_window(&self.foreground())
    }

    pub fn open_keyboard(&self) {
        if self.background.load(Ordering::Relaxed) {
            return;
        }
        self.keyboard.store(true, Ordering::Relaxed);
        let handle = self.handle().clone();
        let _ = handle.clone().run_on_main_thread(move || {
            let app = handle.state::<Arc<App>>();
            if app.background.load(Ordering::Relaxed) {
                return;
            }
            let window = handle.get_webview_window("keyboard").map(Ok).unwrap_or_else(|| build_keyboard(&handle));
            match window {
                Ok(w) => {
                    let _ = w.show();
                    let _ = w.emit("keyboard-open", ());
                }
                Err(_) => handle.state::<Arc<App>>().keyboard.store(false, Ordering::Relaxed),
            }
        });
    }

    fn close_keyboard(&self) {
        if self.keyboard.swap(false, Ordering::Relaxed) {
            if let Some(w) = self.window("keyboard") {
                let _ = w.hide();
            }
        }
    }

    /// What took Vela away from the front, for hunting down surprises. Written
    /// only where a file with this name was put in the data folder by hand.
    pub fn diary(&self, what: &str) {
        let file = self.data.join("diario");
        if !file.is_file() {
            return;
        }
        let front = apps::process_path(apps::owner(apps::foreground())).unwrap_or_default();
        let front = front.rsplit('\\').next().unwrap_or_default();
        if let Ok(mut f) = std::fs::OpenOptions::new().append(true).open(file) {
            let _ = std::io::Write::write_all(&mut f, format!("{} {what} | davanti {front}, Vela visibile {}\n", store::now(), self.visible()).as_bytes());
        }
    }

    /// Puts Vela back in front of a desktop launcher, if that is what covers it.
    pub fn take_back(&self) -> bool {
        let facts = self.foreground();
        let ours = self.main.get();
        ours != 0 && self.visible() && apps::is_shell_launcher(&facts.file) && apps::focus(ours)
    }

    fn stop_input(&self) {
        self.background.store(true, Ordering::Relaxed);
        self.assist.store(false, Ordering::Relaxed);
        self.pad_stream.store(false, Ordering::Relaxed);
        *self.opened.lock().unwrap() = None;
        self.behind.set(0);
        self.media.set(0);
        self.media_tv.store(false, Ordering::Relaxed);
        self.keyboard.store(false, Ordering::Relaxed);
        self.overlay.store(false, Ordering::Relaxed);
    }

    fn stays_in_background(&self) -> bool {
        let s = self.settings.lock().unwrap();
        s.ready && s.open_on_pad
    }
}

// ---- building windows -----------------------------------------------------------------------

fn build_main(handle: &AppHandle) -> tauri::Result<WebviewWindow> {
    // Transparent, so the same page can be a full screen and a menu over a game.
    let window = WebviewWindowBuilder::new(handle, "main", WebviewUrl::App("index.html".into()))
        .title("Vela")
        .decorations(false)
        .shadow(false)
        .transparent(true)
        .resizable(false)
        .fullscreen(true)
        .visible(false)
        .additional_browser_args(BROWSER_ARGS)
        .build()?;
    let handle = handle.clone();
    window.on_window_event(move |event| {
        if let WindowEvent::CloseRequested { api, .. } = event {
            api.prevent_close();
            handle.state::<Arc<App>>().request_leave("quit");
        }
    });
    Ok(window)
}

fn build_keyboard(handle: &AppHandle) -> tauri::Result<WebviewWindow> {
    let monitor = handle.primary_monitor()?;
    let (w, h, x, y) = monitor
        .map(|m| {
            let (size, pos) = (m.size(), m.position());
            let height = (size.height as f64 * 0.47) as u32;
            // As wide as its keys: the app behind stays in sight on both sides.
            let width = ((height as f64 * 3.05) as u32).min(size.width);
            (width, height, pos.x + (size.width - width) as i32 / 2, pos.y + (size.height - height) as i32)
        })
        .unwrap_or((1920, 450, 0, 630));
    let window = WebviewWindowBuilder::new(handle, "keyboard", WebviewUrl::App("index.html?view=keyboard".into()))
        .title("Vela keyboard")
        .decorations(false)
        .shadow(false)
        .transparent(true)
        .resizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        // Typing must land in the app behind, so this window never takes focus.
        .focusable(false)
        .focused(false)
        .visible(false)
        .additional_browser_args(BROWSER_ARGS)
        .build()?;
    window.set_size(tauri::PhysicalSize::new(w, h))?;
    window.set_position(tauri::PhysicalPosition::new(x, y))?;
    Ok(window)
}

// ---- commands ----------------------------------------------------------------------------------

#[tauri::command]
fn boot(app: Shared) -> Boot {
    Boot {
        settings: app.settings.lock().unwrap().clone(),
        locale: user_locale(),
        version: env!("CARGO_PKG_VERSION"),
        mode: if app.overlay.load(Ordering::Relaxed) { "overlay" } else { "shell" },
        games: app.views(),
        launchers: app.launchers.lock().unwrap().clone(),
        run: app.run.lock().unwrap().clone(),
        pad: app.pad.lock().unwrap().clone(),
    }
}

fn user_locale() -> String {
    winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER)
        .open_subkey(r"Control Panel\International")
        .and_then(|k| k.get_value("LocaleName"))
        .unwrap_or_else(|_| "en-US".into())
}

#[tauri::command]
fn scan(app: Shared) {
    app.scan();
}

#[tauri::command(async)]
fn save_settings(app: Shared, mut settings: Settings) -> Result<(), String> {
    let old = {
        let mut slot = app.settings.lock().unwrap();
        // Per-app mouse choices are saved as they change, never from an old page.
        settings.pad_mouse = slot.pad_mouse.clone();
        let old = std::mem::replace(&mut *slot, settings.clone());
        store::write_json(&app.data.join("settings.json"), &settings).map_err(|e| e.to_string())?;
        old
    };
    let startup = |s: &Settings| (s.ready, s.open_at_login, s.open_on_pad);
    // A development or portable copy never registers itself with Windows.
    if startup(&old) != startup(&settings) && settings.ready && !cfg!(debug_assertions) && std::env::var_os("VELA_DATA_DIR").is_none() {
        let mode = if settings.open_at_login {
            Some("")
        } else if settings.open_on_pad {
            Some("--background")
        } else {
            None
        };
        if let Err(e) = system::set_autostart(mode) {
            // What the settings show is what Windows does.
            let mut slot = app.settings.lock().unwrap();
            slot.open_at_login = false;
            slot.open_on_pad = false;
            let _ = store::write_json(&app.data.join("settings.json"), &*slot);
            return Err(e);
        }
    }
    Ok(())
}

#[tauri::command(async)]
fn set_meta(app: Shared, id: String, favorite: Option<bool>, hidden: Option<bool>, pin: Option<u32>, order: Option<u32>) -> Result<(), String> {
    let mut metas = app.metas.lock().unwrap();
    let meta: &mut Meta = metas.entry(id).or_default();
    meta.favorite = favorite.unwrap_or(meta.favorite);
    meta.hidden = hidden.unwrap_or(meta.hidden);
    meta.pin = pin.unwrap_or(meta.pin);
    meta.order = order.unwrap_or(meta.order);
    metas.retain(|_, m| !m.plain());
    store::write_json(&app.data.join("games.json"), &*metas).map_err(|e| e.to_string())
}

/// Looks for covers by title and sends them one by one as "cover-found".
/// False when the player does not want anything looked up online.
#[tauri::command(async)]
fn find_covers(app: Shared, title: String, ask: u64) -> bool {
    let app = app.inner().clone();
    app.asking.store(ask, Ordering::SeqCst);
    if !app.settings.lock().unwrap().online_art {
        return false;
    }
    if title.trim().is_empty() {
        return true;
    }
    let cache = art::cache_dir(&app.data);
    let queue = Mutex::new(art::search(&title).into_iter().enumerate());
    thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| loop {
                let next = queue.lock().unwrap().next();
                let Some((at, found)) = next else { break };
                if app.asking.load(Ordering::SeqCst) != ask {
                    break;
                }
                if let Some(path) = art::download(&found.url, &cache) {
                    let picture = app.picture(&path);
                    app.emit("cover-found", &serde_json::json!({ "ask": ask, "at": at, "key": art::name_for(&path), "title": found.title, "picture": picture }));
                }
            });
        }
    });
    true
}

/// Uses one of the covers just found, or the original one when `key` is missing.
#[tauri::command(async)]
fn set_cover(app: Shared, id: String, key: Option<String>) -> Result<(), String> {
    let Some(key) = key else { return app.set_cover(&id, String::new()) };
    let path = match app.pictures.lock().unwrap().get(&key) {
        Some(Picture::File(path)) if path.parent() == Some(art::cache_dir(&app.data).as_path()) => path.to_string_lossy().into_owned(),
        _ => return Err("missing".into()),
    };
    app.set_cover(&id, path)
}

/// False when the player closed the window without choosing.
#[tauri::command(async)]
fn cover_from_pc(app: Shared, id: String) -> Result<bool, String> {
    let Some(file) = app.handle().dialog().file().add_filter("Pictures", &["png", "jpg", "jpeg", "webp"]).blocking_pick_file() else { return Ok(false) };
    let path = file.into_path().map_err(|e| e.to_string())?;
    let kept = art::keep(&path, &art::cache_dir(&app.data), &id).ok_or("picture")?;
    app.set_cover(&id, kept).map(|_| true)
}

#[tauri::command(async)]
fn add_game(app: Shared) -> Result<Option<String>, String> {
    let Some(file) = app.handle().dialog().file().add_filter("Games", &["exe", "lnk", "url", "bat"]).blocking_pick_file() else { return Ok(None) };
    let path = file.into_path().map_err(|e| e.to_string())?;
    let title = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let text = path.to_string_lossy().into_owned();
    // The shortcut keeps doing the launching, so its arguments stay valid.
    let (exe, dir) = match path.extension().and_then(|e| e.to_str()).map(str::to_lowercase).as_deref() {
        Some("exe") => parts(&apps::Link { target: text.clone(), dir: String::new() }),
        Some("lnk") => apps::resolve(&text).map(|l| parts(&l)).unwrap_or_default(),
        // A web page or a script says nothing about where the game lives.
        _ => (String::new(), String::new()),
    };
    add_custom(&app, Game { id: format!("custom:{}", art::name_for(&text)), title, launch: Launch::exe(&path, &[]), exe, dir, ..Default::default() }).map(Some)
}

/// Puts an app among the games: one from the Start menu, or one of the web apps,
/// which keeps opening inside Vela and counts no play time.
#[tauri::command(async)]
fn add_app_as_game(app: Shared, id: String, title: Option<String>, color: Option<String>) -> Result<String, String> {
    if let Some(name) = id.strip_prefix("web:") {
        WEB_APPS.iter().find(|w| w.0 == name).ok_or("unknown")?;
        let game = Game {
            id: format!("custom:web-{name}"),
            title: title.filter(|t| !t.is_empty()).unwrap_or_else(|| name.to_string()),
            launch: Launch::uri(format!("vela:{id}")),
            color: color.unwrap_or_default(),
            used: store::now(),
            ..Default::default()
        };
        return add_custom(&app, game);
    }
    let entry = apps::installed().into_iter().find(|a| a.id == id).ok_or("missing")?;
    let icon = art::cache_dir(&app.data).join(format!("{}.png", art::name_for(&entry.id)));
    apps::save_icon(&format!("shell:AppsFolder\\{}", entry.id), &icon);
    // A Start menu id can be the app, a link's file, or a link's name.
    let mut link = apps::resolve(&format!("shell:AppsFolder\\{}", entry.id)).unwrap_or_default();
    if link.target.is_empty() && link.dir.is_empty() {
        link = apps::resolve(&entry.id).unwrap_or_default();
        if link.target.is_empty() && link.dir.is_empty() && Path::new(&entry.id).is_file() {
            link.target = entry.id.clone();
        }
    }
    let (exe, dir) = parts(&link);
    let launch = Launch::uri(format!("shell:AppsFolder\\{}", entry.id));
    let is_app = library::packaged_app(&launch, Path::new(&dir));
    let game = Game {
        id: format!("custom:{}", art::name_for(&entry.id)),
        title: entry.name,
        launch,
        exe,
        dir,
        app: is_app,
        art: art::Art { icon: icon.to_string_lossy().into_owned(), ..Default::default() },
        used: store::now(),
        ..Default::default()
    };
    add_custom(&app, game)
}

fn add_custom(app: &Arc<App>, mut game: Game) -> Result<String, String> {
    game.source = "custom".into();
    let title = game.title.clone();
    let id = game.id.clone();
    let added = app.edit_custom(|list| {
        if list.iter().any(|g| g.id == id) {
            return false;
        }
        list.push(game);
        true
    })?;
    if added {
        app.scan();
    }
    Ok(title)
}

#[tauri::command(async)]
fn remove_custom(app: Shared, id: String) -> Result<(), String> {
    app.edit_custom(|list| {
        let before = list.len();
        list.retain(|g| g.id != id);
        before != list.len()
    })?;
    app.scan();
    Ok(())
}

/// Uninstalls a game through its store or its own uninstaller, after the
/// interface has asked. The answer says who took over, so the player can be
/// told what to do next; "none" means Vela found no safe way.
#[tauri::command(async)]
fn uninstall(app: Shared, id: String) -> Result<String, String> {
    let game = app.game(&id).ok_or("missing")?;
    if is_app(&game) {
        return Err("app".into());
    }
    let answer = match library::uninstall::for_game(&game) {
        library::uninstall::Plan::Steam { target } => open_outside(&app, &target).map(|_| "steam"),
        library::uninstall::Plan::Epic { target } => open_outside(&app, &target).map(|_| "epic"),
        library::uninstall::Plan::Gog { target } => open_outside(&app, &target).map(|_| "gog"),
        library::uninstall::Plan::Run { program, args } => run_uninstaller(&app, &program, &args).map(|_| "run"),
        library::uninstall::Plan::None => Ok("none"),
    };
    answer.map(str::to_string)
}

/// Installs a game the player owns but has not put on this PC, after the
/// interface has asked. The store keeps the work: Vela only opens it on the
/// right game, and the answer says who took over.
#[tauri::command(async)]
fn install(app: Shared, id: String) -> Result<String, String> {
    let game = app.game(&id).ok_or("missing")?;
    let answer = match library::install::plan(&game) {
        library::install::Plan::Steam { target } => open_outside(&app, &target).map(|_| "steam"),
        library::install::Plan::Epic { target } => open_outside(&app, &target).map(|_| "epic"),
        library::install::Plan::None => Ok("none"),
    };
    answer.map(str::to_string)
}

/// Opens the uninstaller Windows lists for a game, then watches for the player
/// finishing in it, like any other window Vela opens.
fn run_uninstaller(app: &Arc<App>, program: &str, args: &str) -> Result<(), String> {
    let seen = seen();
    app.assist.store(true, Ordering::Relaxed);
    if !apps::open_command(program, args) {
        app.assist.store(false, Ordering::Relaxed);
        return Err("open".into());
    }
    arm_opened(app, seen, None);
    Ok(())
}

// ---- shortcuts of games added by hand --------------------------------------------

/// What a game added by hand should remember: its program when the shortcut
/// opens one, and the folder when the folder is the game's alone.
fn parts(link: &apps::Link) -> (String, String) {
    let target = Path::new(&link.target);
    if target.is_file() && target.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe")) {
        let parent = target.parent().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
        return (link.target.clone(), own_dir(&parent).then_some(parent).unwrap_or_default());
    }
    // A shortcut to anything else says nothing; a Store game has only a folder.
    let dir = if link.target.is_empty() { link.dir.clone() } else { String::new() };
    (String::new(), own_dir(&dir).then_some(dir).unwrap_or_default())
}

/// The shortcut a game launches through, when it is one Vela can follow.
fn follow(launch: &Launch) -> Option<apps::Link> {
    let target = match launch {
        Launch::Uri { target } if target.starts_with("shell:AppsFolder\\") => target.as_str(),
        Launch::Exe { target, .. } if target.to_lowercase().ends_with(".lnk") => target.as_str(),
        _ => return None,
    };
    apps::resolve(target)
}

/// Learns where a game really lives, by following the shortcut it starts with.
/// The launch itself is never touched: the shortcut keeps its arguments.
fn place(game: &mut Game) -> bool {
    let Some(link) = follow(&game.launch) else { return false };
    let (exe, dir) = parts(&link);
    if game.exe == exe && game.dir == dir {
        return false;
    }
    game.exe = exe;
    game.dir = dir;
    true
}

/// Fills exe and dir of games saved before Vela could follow their shortcut,
/// and works out which saved Store entries are apps, not games. Ids, titles
/// and launches are never touched.
fn repair(list: &mut Vec<Game>) -> bool {
    let mut changed = false;
    for game in list.iter_mut() {
        let unknown = game.exe.is_empty() || !Path::new(&game.exe).extension().is_some_and(|e| e.eq_ignore_ascii_case("exe"));
        if unknown {
            changed |= place(game);
        }
        let app = library::packaged_app(&game.launch, Path::new(&game.dir));
        if app != game.app {
            game.app = app;
            changed = true;
        }
        if game.app && art::drop_web(&mut game.art) {
            game.color.clear();
            changed = true;
        }
    }
    changed
}

/// A folder that belongs to one program alone, so watching it is safe. Windows
/// itself and the player's own rooms are shared ground.
fn own_dir(dir: &str) -> bool {
    own_folder(dir, &env_dir("SystemRoot", r"C:\Windows"), &env_dir("USERPROFILE", ""))
}

/// A path from the environment, or a guess when it is not there.
fn env_dir(name: &str, fallback: &str) -> String {
    std::env::var_os(name).map(|v| v.to_string_lossy().into_owned()).unwrap_or_else(|| fallback.into())
}

/// `own_dir` over given roots, for tests: drive roots, Windows and everything
/// in it, the program folders, the profile and its front rooms are shared;
/// folders inside those (save Windows) are a program's own.
fn own_folder(dir: &str, windows: &str, profile: &str) -> bool {
    let (d, w, p) = (normal(dir), normal(windows), normal(profile));
    if d.len() < 4 {
        return false; // A drive, or nothing.
    }
    if d == w || d.starts_with(&format!("{w}\\")) {
        return false;
    }
    if let Some((drive, rest)) = d.split_once('\\') {
        if drive.len() == 2 && drive.ends_with(':') && !rest.contains('\\') && ["program files", "program files (x86)", "programdata"].contains(&rest) {
            return false;
        }
    }
    if p.len() > 3 {
        if d == p {
            return false;
        }
        if let Some(rest) = d.strip_prefix(&format!("{p}\\")) {
            // The rooms right inside the profile, and AppData, are everyone's.
            let appdata = matches!(rest, "appdata\\local" | "appdata\\roaming" | "appdata\\local\\programs");
            if appdata || rest.split('\\').count() == 1 {
                return false;
            }
        }
    }
    true
}

#[tauri::command(async)]
fn play(app: Shared, id: String) -> Result<(), String> {
    let game = app.game(&id).ok_or("missing")?;
    if is_app(&game) {
        // The page opens apps with `open_app`; launched as a game, one would
        // leave a launch screen behind that nothing ever clears.
        return Err("app".into());
    }
    if !game.installed {
        // Its page installs these; there is nothing on this PC to run.
        return Err("install".into());
    }
    if app.run.lock().unwrap().as_ref().is_some_and(|r| r.id == id && r.phase == Phase::Running) {
        app.emit_to("main", "leave", &"resume");
        return Ok(());
    }
    session::launch(&app, &game)
}

/// True when this game is really an app from the Apps screen: those open like
/// a double click, never as a launch, so no launch screen is ever left behind.
fn is_app(game: &Game) -> bool {
    !game.launch.app().is_empty()
}

/// Marks the game an app was made from as just opened, so it keeps its place
/// near the front of Home. False when no game was made from it.
fn marked(list: &mut Vec<Game>, id: &str, now: u64) -> bool {
    list.iter_mut().find(|g| g.launch.app() == id).map(|g| g.used = now).is_some()
}

#[tauri::command(async)]
fn cancel_launch(app: Shared) {
    // The interface is answered at once; the game may still wake up later.
    let front = app.in_front();
    let run = app.run.lock().unwrap().take_if(|r| r.phase == Phase::Launching);
    if let Some(run) = run {
        app.cancelled.lock().unwrap().push(session::Cancelled::new(run, front));
    }
    app.send_run();
}

/// Back to the game. The interface has already faded out.
#[tauri::command(async)]
fn resume(app: Shared) -> Result<(), String> {
    let window = app.run.lock().unwrap().as_ref().map(|r| r.window).unwrap_or(0);
    let back = if window != 0 { window } else { app.media.get() };
    let back = if back != 0 { back } else { app.behind.get() };
    app.step_aside(back);
    Ok(())
}

#[tauri::command(async)]
fn hide(app: Shared) {
    app.step_aside(app.media.get());
}

/// The menu over the game becomes the whole Vela.
#[tauri::command(async)]
fn to_shell(app: Shared) {
    app.go_home();
}

/// The page has finished fading in the full screen.
#[tauri::command]
fn shown(app: Shared) {
    if !app.overlay.load(Ordering::Relaxed) {
        app.backdrop(false);
        app.shown.store(true, Ordering::Relaxed);
    }
}

/// The page is about to fade out: what is behind must show through.
#[tauri::command]
fn see_through(app: Shared) {
    app.shown.store(false, Ordering::Relaxed);
    app.backdrop(true);
}

/// Waits until Vela really covers the screen, so nothing can show between the
/// game and it. Gives up after a while: a game the player wants to close must
/// close even if Windows keeps Vela behind.
fn wait_cover(app: &App) {
    for _ in 0..75 {
        if app.shown.load(Ordering::Relaxed) && app.in_front() {
            return;
        }
        thread::sleep(Duration::from_millis(40));
    }
}

#[tauri::command(async)]
fn close_game(app: Shared, force: bool) -> bool {
    let Some(run) = app.run.lock().unwrap().clone() else { return true };
    if force {
        return force_close(&app, &run);
    }
    // Vela comes up first, so the game's windows disappear behind it and the
    // desktop is never seen for an instant. If the game then refuses to close,
    // the question about forcing it is already in Vela.
    app.shown.store(false, Ordering::Relaxed);
    app.show("shell");
    wait_cover(&app);
    for w in apps::windows().iter().filter(|w| run.pids.contains(&w.pid)) {
        apps::close_window(w.hwnd);
    }
    // The game may take its time, and the watch thread may notice first.
    // Whoever still owns the run is the one that finishes it.
    let mut quiet = 0;
    for _ in 0..24 {
        thread::sleep(Duration::from_millis(500));
        let current = app.run.lock().unwrap().clone();
        let names = current.as_ref().filter(|r| r.id == run.id && r.started == run.started).map(|r| &r.names).unwrap_or(&run.names);
        if session::gone(names) {
            quiet += 1;
            // Gone for about a second: it is really over.
            if quiet >= 2 {
                if let Some(current) = current.filter(|r| r.id == run.id && r.started == run.started) {
                    app.end(&current, Some(Session { id: current.id.clone(), start: current.started, secs: current.secs }));
                }
                return true;
            }
        } else {
            quiet = 0;
        }
    }
    false
}

/// Kills the game's own processes and tells whether they stayed dead. A pid the
/// system handed to another program is never touched, and a failed close leaves
/// the run alone.
fn force_close(app: &App, run: &Run) -> bool {
    let kill = |names: &HashMap<u32, String>| {
        let live = session::running();
        for (pid, name) in names {
            if live.get(pid) == Some(name) {
                apps::kill(*pid);
            }
        }
    };
    let mut names = session::current_procs(app, run);
    kill(&names);
    for _ in 0..10 {
        thread::sleep(Duration::from_millis(500));
        // A child can appear while the first ones are dying.
        names.extend(session::current_procs(app, run));
        kill(&names);
        if session::gone(&names) {
            let current = app.run.lock().unwrap().clone().filter(|r| r.id == run.id && r.started == run.started);
            if let Some(current) = current {
                app.end(&current, Some(Session { id: current.id.clone(), start: current.started, secs: current.secs }));
            }
            return true;
        }
    }
    false
}

#[tauri::command(async)]
fn sessions(app: Shared) -> Vec<Session> {
    app.sessions.lock().unwrap().clone()
}

#[derive(Serialize, Default)]
struct GameInfo {
    #[serde(flatten)]
    update: library::Update,
    /// When its folder was made, in Unix seconds; 0 when unknown.
    installed: u64,
}

#[tauri::command(async)]
fn game_info(app: Shared, id: String) -> GameInfo {
    let Some(game) = app.game(&id) else { return GameInfo::default() };
    let made = if game.dir.len() > 3 { std::fs::metadata(&game.dir).and_then(|m| m.created()).ok() } else { None };
    let installed = made.and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0);
    GameInfo { update: library::update(&game), installed }
}

#[tauri::command(async)]
fn store_info(app: Shared, id: String, lang: String, refresh: bool) -> Option<library::info::Details> {
    let game = app.game(&id)?;
    if game.launch.app().starts_with("web:") {
        return None;
    }
    let online = app.settings.lock().unwrap().online_art;
    let mut details = library::info::load(&app.data, &game, &lang, online, refresh)?;
    let cache = art::cache_dir(&app.data);
    for url in &mut details.screenshots {
        *url = art::cached(url, &cache).map(|path| app.picture(&path)).unwrap_or_default();
    }
    if !online {
        details.screenshots.retain(|key| !key.is_empty());
    }
    Some(details)
}

/// Votes, reviews, news and achievements. Asked after `store_info`, which finds
/// the game in the store.
#[tauri::command(async)]
fn store_live(app: Shared, id: String, lang: String) -> Option<library::live::Live> {
    let game = app.game(&id)?;
    let online = app.settings.lock().unwrap().online_art;
    let number = library::info::steam_app(&app.data, &id).or_else(|| id.strip_prefix("steam:")?.parse().ok());
    let mut live = library::live::load(&app.data, &game, number, &lang, online);
    let cache = art::cache_dir(&app.data);
    let news = live.news.iter_mut().map(|n| &mut n.picture);
    let trophies = live.trophies.iter_mut().flat_map(|t| &mut t.list).map(|t| &mut t.picture);
    thread::scope(|s| {
        for url in news.chain(trophies).filter(|u| !u.is_empty()) {
            let (app, cache) = (&app, &cache);
            s.spawn(move || {
                let path = if online { art::download(url, cache) } else { art::cached(url, cache) };
                *url = path.map(|p| app.picture(&p)).unwrap_or_default();
            });
        }
    });
    Some(live)
}

/// A silent clip of the game, as raw bytes; empty when there is none.
#[tauri::command(async)]
fn game_clip(app: Shared, id: String) -> tauri::ipc::Response {
    let online = app.settings.lock().unwrap().online_art && app.game(&id).is_some();
    let number = library::info::steam_app(&app.data, &id).or_else(|| id.strip_prefix("steam:")?.parse().ok());
    tauri::ipc::Response::new(number.filter(|_| online).and_then(|n| library::live::clip(&app.data, n)).unwrap_or_default())
}

#[tauri::command(async)]
fn game_shot(app: Shared, id: String, index: usize) -> Option<String> {
    if !app.settings.lock().unwrap().online_art || app.game(&id).is_none() {
        return None;
    }
    library::info::screenshot(&app.data, &id, index).map(|path| app.picture(&path))
}

#[tauri::command(async)]
fn game_size(app: Shared, id: String) -> u64 {
    fn size(dir: &Path) -> u64 {
        std::fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| match e.file_type() {
                Ok(t) if t.is_dir() => size(&e.path()),
                Ok(t) if t.is_file() => e.metadata().map(|m| m.len()).unwrap_or(0),
                _ => 0,
            })
            .sum()
    }
    app.game(&id).filter(|g| g.dir.len() > 3).map(|g| size(Path::new(&g.dir))).unwrap_or(0)
}

#[derive(Serialize)]
struct AppView {
    id: String,
    name: String,
    icon: String,
}

#[tauri::command(async)]
fn list_apps(app: Shared) -> Vec<AppView> {
    let list = apps::installed();
    let mut pictures = app.pictures.lock().unwrap();
    list.into_iter()
        .map(|a| {
            let key = art::name_for(&a.id);
            pictures.insert(key.clone(), Picture::AppIcon(a.id.clone()));
            AppView { id: a.id, name: a.name, icon: format!("http://art.localhost/{key}") }
        })
        .collect()
}

#[tauri::command(async)]
fn open_app(app: Shared, id: String) -> Result<(), String> {
    if let Some(name) = id.strip_prefix("web:") {
        open_web(&app, name)?;
        app.used(&id);
        return Ok(());
    }
    open_outside(&app, &format!("shell:AppsFolder\\{id}"))?;
    // Like a web app, an app standing among the games keeps its place at the front.
    app.used(&id);
    Ok(())
}

/// The arrows for web pages, told whether Vela's animations are off.
fn web_script(still: bool) -> String {
    WEB_SCRIPT.replacen("var STILL = false;", &format!("var STILL = {still};"), 1)
}

/// The lean-back layer for a site with no TV page of its own, chosen by the
/// host of its address. YouTube has a real TV page and keeps it; every other
/// site keeps the plain walking, untouched.
fn site_script(host: &str) -> Option<&'static str> {
    let own = |site: &str| host == site || host.ends_with(&format!(".{site}"));
    if own("netflix.com") {
        Some(NETFLIX_SCRIPT)
    } else if own("spotify.com") {
        Some(SPOTIFY_SCRIPT)
    } else if own("twitch.tv") {
        Some(TWITCH_SCRIPT)
    } else {
        None
    }
}

fn open_web(app: &Arc<App>, name: &str) -> Result<(), String> {
    let &(_, address, tv) = WEB_APPS.iter().find(|w| w.0 == name).ok_or("unknown")?;
    if let Some(old) = app.window("media") {
        let _ = old.destroy();
        thread::sleep(Duration::from_millis(150));
    }
    let url: Url = address.parse().map_err(|_| "address")?;
    let site = url.host_str().and_then(site_script);
    let mut builder = WebviewWindowBuilder::new(app.handle(), "media", WebviewUrl::External(url))
        .title(name)
        .decorations(false)
        .shadow(false)
        .fullscreen(true)
        .initialization_script(CURSOR_SCRIPT)
        .additional_browser_args(BROWSER_ARGS);
    if tv {
        builder = builder.user_agent(TV_AGENT).initialization_script(TV_SCRIPT);
    } else {
        builder = builder.initialization_script(web_script(app.settings.lock().unwrap().motion == "off"));
        // A site with no TV page of its own gets a lean-back one, after the
        // plain walking, and a dark start with no white flash.
        if let Some(site) = site {
            builder = builder.background_color(NIGHT).initialization_script(site);
        }
    }
    let window = builder.build().map_err(|e| e.to_string())?;
    let h = window.hwnd().map_err(|e| e.to_string())?.0 as isize;
    app.media_tv.store(tv, Ordering::Relaxed);
    app.media.set(h);
    let shared = app.clone();
    window.on_window_event(move |event| {
        if matches!(event, WindowEvent::Destroyed) && shared.media.get() == h {
            shared.media.set(0);
        }
    });
    apps::focus(h);
    Ok(())
}

#[tauri::command(async)]
fn open_page(app: Shared, page: String) -> Result<(), String> {
    if library::info::store_link(&page) {
        return open_outside(&app, &page);
    }
    let target = system::settings_page(&page).ok_or("unknown")?;
    open_outside(&app, target)
}

/// Opens the official page of a launcher in the player's browser.
#[tauri::command(async)]
fn get_launcher(app: Shared, id: String) -> Result<(), String> {
    let url = app.launchers.lock().unwrap().iter().find(|l| l.id == id).map(|l| l.url).ok_or("unknown")?;
    open_outside(&app, url)
}

#[tauri::command(async)]
fn desktop(app: Shared) {
    app.assist.store(true, Ordering::Relaxed);
    // The player chose the desktop: nothing that closes later may bring Vela
    // back on its own.
    *app.opened.lock().unwrap() = None;
    app.step_aside(0);
}

// ---- coming back after an opening ---------------------------------------------

/// Who is in front and what is open now. Taken before opening anything, or a
/// quick app would look like one that was already there.
fn seen() -> apps::Opened {
    apps::Opened { before: apps::foreground(), known: apps::windows().iter().map(|w| w.hwnd).collect(), ..Default::default() }
}

/// Opens something of Windows and watches for the player closing it.
fn open_outside(app: &Arc<App>, target: &str) -> Result<(), String> {
    let seen = seen();
    app.assist.store(true, Ordering::Relaxed);
    if !apps::open(target) {
        app.assist.store(false, Ordering::Relaxed);
        return Err("open".into());
    }
    arm_opened(app, seen, None);
    Ok(())
}

/// The player is going into something Vela opened: watch for them closing it,
/// and bring Vela back when they are done. `seen` is the screen before the
/// opening; `follow` is the window itself, when it is already known.
fn arm_opened(app: &Arc<App>, seen: apps::Opened, follow: Option<isize>) {
    let serial = app.openings.fetch_add(1, Ordering::Relaxed) + 1;
    *app.opened.lock().unwrap() = Some(apps::Opened { follow, serial, ..seen });
    let shared = app.clone();
    thread::spawn(move || opened_watch(shared, serial));
}

/// Runs while the player is away in what Vela opened. Looks four times a
/// second; the rules themselves are in `apps::step`, tried without Windows.
fn opened_watch(app: Arc<App>, serial: u64) {
    // The app behind the window we follow, so a replacing window can be told apart.
    let mut app_id = String::new();
    loop {
        thread::sleep(Duration::from_millis(250));
        let Some(o) = app.opened.lock().unwrap().clone().filter(|o| o.serial == serial) else { return };
        // Vela was closed, or waits in the background for the controller.
        if app.background.load(Ordering::Relaxed) || app.main.get() == 0 {
            return;
        }
        let front = apps::foreground();
        let alive = o.follow.is_some_and(apps::alive);
        if let Some(w) = o.follow.filter(|_| app_id.is_empty()) {
            app_id = apps::identity(w);
        }
        // Only once the window is gone does the rest of its app matter.
        let lost = o.follow.is_some() && !alive;
        let ours = |w: isize| !app_id.is_empty() && apps::identity(w) == app_id;
        let look = apps::Look {
            front,
            desktop: apps::is_desktop(front),
            vela: apps::owner(front) == std::process::id(),
            old: o.known.contains(&front),
            same: lost && ours(front),
            others: lost && apps::windows().iter().any(|w| w.hwnd != front && ours(w.hwnd)),
            alive,
            game: app.run.lock().unwrap().is_some(),
            ms: 250,
        };
        let (plan, next) = apps::step(&o, &look);
        if next.follow != o.follow {
            app_id = next.follow.map(apps::identity).unwrap_or_default();
        }
        // The looking took a moment: another opening may have replaced this
        // one, or Vela may have been closed. Then this watcher is done, and
        // what it says is worth nothing.
        {
            let mut slot = app.opened.lock().unwrap();
            if !slot.as_ref().is_some_and(|cur| cur.serial == serial) {
                return;
            }
            *slot = Some(next);
        }
        match plan {
            apps::Plan::ComeBack => {
                // On the thread that also closes windows, so Vela cannot be
                // closed between the last check and the showing. Taking the
                // opening out is what gives the right to come back.
                let shared = app.clone();
                let _ = app.handle().run_on_main_thread(move || {
                    let mine = shared.opened.lock().unwrap().take_if(|o| o.serial == serial).is_some();
                    if mine && !shared.background.load(Ordering::Relaxed) && shared.main.get() != 0 {
                        shared.assist.store(false, Ordering::Relaxed);
                        shared.show("shell");
                    }
                });
                return;
            }
            apps::Plan::Stay => {
                finish_opened(&app, serial);
                return;
            }
            apps::Plan::Watch(_) => {}
        }
    }
}

/// Forgets the opening, if it is still this one.
fn finish_opened(app: &App, serial: u64) {
    let mut slot = app.opened.lock().unwrap();
    if slot.as_ref().is_some_and(|o| o.serial == serial) {
        *slot = None;
    }
}

#[derive(Serialize)]
struct WindowView {
    hwnd: isize,
    title: String,
    icon: String,
    game: bool,
}

#[tauri::command(async)]
fn open_windows(app: Shared) -> Vec<WindowView> {
    let pids = app.run.lock().unwrap().as_ref().map(|r| r.pids.clone()).unwrap_or_default();
    let list = apps::windows();
    let mut pictures = app.pictures.lock().unwrap();
    list.into_iter()
        .map(|w| {
            let key = art::name_for(&w.exe);
            pictures.entry(key.clone()).or_insert(Picture::AppIcon(w.exe.clone()));
            WindowView { hwnd: w.hwnd, title: w.title, icon: format!("http://art.localhost/{key}"), game: pids.contains(&w.pid) }
        })
        .collect()
}

#[tauri::command(async)]
fn focus_window(app: Shared, hwnd: isize) -> bool {
    if !apps::windows().iter().any(|w| w.hwnd == hwnd) {
        app.step_aside(0);
        return false;
    }
    app.assist.store(true, Ordering::Relaxed);
    // The window is known already: follow it straight away.
    arm_opened(&app, seen(), Some(hwnd));
    app.step_aside(hwnd)
}

#[tauri::command(async)]
fn close_open_window(hwnd: isize) -> bool {
    apps::windows().iter().any(|w| w.hwnd == hwnd) && apps::close_window(hwnd)
}

#[tauri::command(async)]
fn close_media(app: Shared) {
    if let Some(w) = app.window("media") {
        let _ = w.close();
    }
}

#[tauri::command(async)]
fn media_open(app: Shared) -> bool {
    app.media.get() != 0
}

#[tauri::command(async)]
fn status() -> system::Status {
    system::status()
}
#[tauri::command(async)]
fn perf() -> system::Perf {
    system::perf()
}
#[tauri::command(async)]
fn sound() -> Result<system::Sound, String> {
    system::sound()
}
#[tauri::command(async)]
fn set_sound(level: Option<u8>, muted: Option<bool>) -> Result<system::Sound, String> {
    system::set_sound(level, muted)
}
#[tauri::command(async)]
fn outputs() -> Result<Vec<system::Output>, String> {
    system::outputs()
}
#[tauri::command(async)]
fn set_output(id: String) -> Result<(), String> {
    system::set_output(&id)
}
#[tauri::command(async)]
fn brightness(level: Option<u8>) -> Option<u8> {
    system::brightness(level)
}
#[tauri::command(async)]
fn power(action: String) -> Result<(), String> {
    system::power(&action)
}
#[tauri::command(async)]
fn game_bar() -> bool {
    system::game_bar_uses_guide()
}
#[tauri::command(async)]
fn set_game_bar(on: bool) -> Result<(), String> {
    system::set_game_bar_uses_guide(on)
}
#[tauri::command]
fn rumble(app: Shared, strength: f32, ms: u64, tick: Option<bool>, level: Option<f32>) {
    // `level` is a strength being tried out, before it is saved.
    let level = level.unwrap_or_else(|| app.settings.lock().unwrap().rumble_level);
    if level > 0.0 {
        pad::rumble(pad::felt(strength, level), ms, tick.unwrap_or(false));
    }
}

/// The controller test reads the raw state from the stream this turns on.
#[tauri::command(async)]
fn pad_stream(app: Shared, on: bool) {
    app.pad_stream.store(on, Ordering::Relaxed);
}

#[tauri::command(async)]
fn pad_mouse(app: Shared, on: Option<bool>) -> bool {
    let facts = apps::facts(app.behind.get());
    if let Some(on) = on {
        let key = {
            let run = app.run.lock().unwrap();
            let game = run.as_ref().filter(|r| r.pids.contains(&facts.owner)).map(|r| r.id.clone());
            pad_mouse_key(&facts.file, game.as_deref())
        };
        if let Some(key) = key {
            let mut settings = app.settings.lock().unwrap();
            settings.pad_mouse.insert(key, on);
            let _ = store::write_json(&app.data.join("settings.json"), &*settings);
        }
    }
    // The switch is on when the pad drives the page: as a mouse, or as keys and a mouse.
    matches!(app.route_window(&facts), Route::Pointer | Route::Web)
}

#[tauri::command(async)]
fn type_text(text: String) {
    input::type_text(&text);
}
#[tauri::command(async)]
fn type_key(name: String, mods: Option<Vec<String>>) {
    input::stroke(&name, &mods.unwrap_or_default());
}
/// Where the keyboard's top edge goes: a side of the screen, or past it with
/// only a strip left in sight.
fn keyboard_edge(screen: (i32, i32), tall: i32, top: bool, aside: bool) -> i32 {
    let hidden = if aside { tall - tall / 10 } else { 0 };
    if top { screen.0 - hidden } else { screen.0 + screen.1 - tall + hidden }
}

/// To the top of the screen or back down, off whatever it was covering; or
/// aside for a moment, to look below.
#[tauri::command(async)]
fn move_keyboard(app: Shared, top: bool, aside: bool) {
    let Some(window) = app.window("keyboard") else { return };
    if let (Ok(Some(monitor)), Ok(size), Ok(at)) = (window.primary_monitor(), window.outer_size(), window.outer_position()) {
        let y = keyboard_edge((monitor.position().y, monitor.size().height as i32), size.height as i32, top, aside);
        // A short slide. From one side to the other it just appears there.
        let way = y - at.y;
        if way.abs() < size.height as i32 {
            for step in 1..12 {
                let left = 1.0 - step as f32 / 12.0;
                let _ = window.set_position(tauri::PhysicalPosition::new(at.x, y - (way as f32 * left * left * left) as i32));
                thread::sleep(Duration::from_millis(12));
            }
        }
        let _ = window.set_position(tauri::PhysicalPosition::new(at.x, y));
    }
}
#[tauri::command(async)]
fn close_keyboard(app: Shared) {
    app.close_keyboard();
}

/// Closes Vela. It keeps waiting for the controller only if the player asked for it.
#[tauri::command(async)]
fn quit(app: Shared) {
    app.step_aside(0);
    app.stop_input();
    if app.stays_in_background() {
        for label in ["main", "media", "keyboard"] {
            if let Some(w) = app.window(label) {
                let _ = w.destroy();
            }
        }
        app.main.set(0);
        return;
    }
    app.quitting.store(true, Ordering::Relaxed);
    app.handle().exit(0);
}

// ---- start --------------------------------------------------------------------------------------

fn serve_picture(app: &App, path: &str) -> Response<Vec<u8>> {
    let missing = || Response::builder().status(StatusCode::NOT_FOUND).body(vec![]).unwrap();
    let key = path.trim_start_matches('/');
    let Some(picture) = app.pictures.lock().unwrap().get(key).cloned() else { return missing() };
    let file = match picture {
        Picture::File(path) => path,
        Picture::AppIcon(id) => {
            let file = art::cache_dir(&app.data).join(format!("{key}.png"));
            // Full paths are files, everything else is a Start menu id.
            let source = if Path::new(&id).is_absolute() { id } else { format!("shell:AppsFolder\\{id}") };
            if !file.is_file() && !apps::save_icon(&source, &file) {
                return missing();
            }
            file
        }
    };
    let Ok(bytes) = std::fs::read(&file) else { return missing() };
    let mime = match image::guess_format(&bytes) {
        Ok(image::ImageFormat::Png) => "image/png",
        Ok(image::ImageFormat::WebP) => "image/webp",
        Ok(image::ImageFormat::Jpeg) => "image/jpeg",
        _ => return missing(),
    };
    Response::builder().header(header::CONTENT_TYPE, mime).header(header::CACHE_CONTROL, "max-age=86400").body(bytes).unwrap()
}

fn main() {
    let shared = Arc::new(App::new());
    let pictures = shared.clone();
    let background = std::env::args().any(|a| a == "--background");
    #[cfg(feature = "store")]
    let background = background || system::started_at_login() && !shared.settings.lock().unwrap().open_at_login;

    let mut builder = tauri::Builder::default();
    // Two copies would both answer to the controller. Test copies are on their own.
    if std::env::var_os("VELA_DATA_DIR").is_none() {
        builder = builder.plugin(tauri_plugin_single_instance::init(|handle, args, _| {
            if !args.iter().any(|a| a == "--background") {
                handle.state::<Arc<App>>().go_home();
            }
        }));
    }
    // The Microsoft Store updates its own copy.
    #[cfg(feature = "updater")]
    {
        builder = builder.plugin(tauri_plugin_updater::Builder::new().build());
    }
    builder
        .plugin(tauri_plugin_dialog::init())
        .manage(shared.clone())
        .register_asynchronous_uri_scheme_protocol("art", move |_, request, responder| {
            let app = pictures.clone();
            let path = request.uri().path().to_string();
            thread::spawn(move || responder.respond(serve_picture(&app, &path)));
        })
        .invoke_handler(tauri::generate_handler![
            boot, scan, save_settings, set_meta, find_covers, set_cover, cover_from_pc, add_game, add_app_as_game, remove_custom, uninstall, install, play, cancel_launch, resume, hide, to_shell, shown, see_through, close_game,
            sessions, game_size, game_info, store_info, store_live, game_clip, game_shot, list_apps, open_app, open_page, get_launcher, desktop, open_windows, focus_window, close_open_window, close_media,
            media_open, status, perf, sound, set_sound, outputs, set_output, brightness, power, game_bar, set_game_bar, rumble, pad_stream, type_text,
            type_key, move_keyboard, close_keyboard, pad_mouse, quit
        ])
        .setup(move |tauri| {
            let _ = shared.handle.set(tauri.handle().clone());
            if !background || !shared.stays_in_background() {
                shared.show("shell");
            }
            #[cfg(feature = "updater")]
            if !cfg!(debug_assertions) && std::env::var_os("VELA_DATA_DIR").is_none() {
                let handle = tauri.handle().clone();
                tauri::async_runtime::spawn(async move {
                    use tauri_plugin_updater::UpdaterExt;
                    let result: tauri_plugin_updater::Result<()> = async {
                        let updater = handle.updater_builder().timeout(Duration::from_secs(60)).build()?;
                        if let Some(update) = updater.check().await? {
                            let installer = update.download(|_, _| {}, || {}).await?;
                            // Installing closes Vela: never while a game is starting or being played.
                            while handle.state::<Arc<App>>().run.lock().unwrap().is_some() {
                                let _ = tauri::async_runtime::spawn_blocking(|| thread::sleep(Duration::from_secs(5))).await;
                            }
                            update.install(installer)?;
                            handle.restart();
                        }
                        Ok(())
                    }.await;
                    if let Err(error) = result {
                        handle.state::<Arc<App>>().diary(&format!("updater: {error}"));
                    }
                });
            }
            shared.scan();
            session::watch(shared.clone());
            pad::start(shared.clone());
            focus::start(shared.clone());
            hotkey::listen(shared.clone());
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("Vela could not start")
        .run(|handle, event| {
            if let RunEvent::ExitRequested { api, .. } = event {
                let app = handle.state::<Arc<App>>();
                if app.stays_in_background() && !app.quitting.load(Ordering::Relaxed) {
                    // Every window is closed, however that happened.
                    app.stop_input();
                    app.main.set(0);
                    api.prevent_exit();
                }
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_keyboard_moved_aside_leaves_a_strip() {
        let at = |top, aside| keyboard_edge((0, 1080), 500, top, aside);
        assert_eq!((at(false, false), at(true, false)), (580, 0));
        assert_eq!((at(false, true), at(true, true)), (1030, -450));
    }

    #[test]
    fn saved_pad_mouse_key_is_the_game_or_the_program_name() {
        // A game keeps its choice under its own id, whatever the program is called.
        assert_eq!(pad_mouse_key("shipping.exe", Some("steam:42")).as_deref(), Some("steam:42"));
        // Other apps go by the file name alone, in lower case, so a move or an update keeps the choice.
        assert_eq!(pad_mouse_key(r"C:\Games\Update\App.EXE", None).as_deref(), Some("app.exe"));
        assert_eq!(pad_mouse_key("C:/Tools/App.exe", None).as_deref(), Some("app.exe"));
        assert_eq!(pad_mouse_key("", None), None);
    }

    #[test]
    fn saved_pad_mouse_choice_wins_over_the_automatic_rule() {
        let mut choices = HashMap::new();
        choices.insert("app.exe".to_string(), false);
        choices.insert("steam:42".to_string(), true);
        assert_eq!(pad_mouse_choice(&choices, r"D:\Apps\App.exe", None), Some(false));
        assert_eq!(pad_mouse_choice(&choices, "shipping.exe", Some("steam:42")), Some(true));
        // A game's id key beats the program name.
        choices.insert("shipping.exe".to_string(), false);
        assert_eq!(pad_mouse_choice(&choices, "shipping.exe", Some("steam:42")), Some(true));
        // An app with no saved choice follows the automatic rule.
        assert_eq!(pad_mouse_choice(&choices, "other.exe", None), None);
        let start = |choice| pad::route(pad::Front::Other, false, false, false, choice, false);
        assert_eq!(start(None), Route::Nobody);
        assert_eq!(start(Some(true)), Route::Pointer);
    }

    #[test]
    fn web_pages_learn_that_animations_are_off() {
        assert!(web_script(true).contains("var STILL = true;"));
        assert!(web_script(false).contains("var STILL = false;"));
    }

    #[test]
    fn lean_back_layers_are_chosen_by_the_sites_own_host() {
        // The three sites with no TV page of their own get their layer.
        assert_eq!(site_script("netflix.com"), Some(NETFLIX_SCRIPT));
        assert_eq!(site_script("www.netflix.com"), Some(NETFLIX_SCRIPT));
        assert_eq!(site_script("open.spotify.com"), Some(SPOTIFY_SCRIPT));
        assert_eq!(site_script("twitch.tv"), Some(TWITCH_SCRIPT));
        // A lookalike host gets nothing, and neither does any other site.
        assert_eq!(site_script("netflix.com.example.org"), None);
        assert_eq!(site_script("twitch.tv.evil.io"), None);
        assert_eq!(site_script("www.youtube.com"), None);
        assert_eq!(site_script("www.primevideo.com"), None);
        assert_eq!(site_script(""), None);
    }

    const W: &str = r"C:\Windows";
    const P: &str = r"C:\Users\jela";

    #[test]
    fn shared_folders_are_not_game_folders() {
        for dir in ["C:\\Games\\My", "D:\\Store\\Pkg", "C:\\Program Files\\WindowsApps\\One.Pkg"] {
            assert!(own_folder(dir, W, P), "{dir}");
        }
        for dir in [
            "C:\\",
            "C:\\Windows",
            "C:\\Windows\\System32",
            "C:\\Program Files",
            "C:\\Program Files (x86)",
            "C:\\ProgramData",
            "D:\\Program Files",
            "D:\\Program Files (x86)",
            "D:\\ProgramData",
            "C:\\Users\\jela",
            "C:\\Users\\jela\\Desktop",
            "C:\\Users\\jela\\Downloads",
            "C:\\Users\\jela\\AppData\\Local",
            "C:\\Users\\jela\\AppData\\Roaming",
            "C:\\Users\\jela\\AppData\\Local\\Programs",
        ] {
            assert!(!own_folder(dir, W, P), "{dir}");
        }
        // Inside the shared rooms a program may still have its own place.
        for dir in ["C:\\Program Files\\My", "C:\\ProgramData\\My", "C:\\Users\\jela\\Desktop\\My", "C:\\Users\\jela\\AppData\\Local\\Programs\\My"] {
            assert!(own_folder(dir, W, P), "{dir}");
        }
        // But nothing inside Windows is ever a game's own.
        assert!(!own_folder("C:\\Windows\\My", W, P));
    }

    #[test]
    fn a_game_is_what_a_shortcut_opens() {
        let dir = std::env::temp_dir().join("vela-parts");
        let _ = std::fs::create_dir_all(&dir);
        let exe = dir.join("game.exe");
        std::fs::write(&exe, b"x").unwrap();
        let text = exe.to_string_lossy().into_owned();
        // A program is remembered, with its folder when the folder is its own.
        let (found, folder) = parts(&apps::Link { target: text.clone(), dir: String::new() });
        assert_eq!(found, text);
        assert_eq!(folder.to_lowercase(), dir.to_string_lossy().into_owned().to_lowercase());
        // A shortcut to anything but a program says nothing at all.
        std::fs::write(dir.join("play.url"), b"x").unwrap();
        let link = dir.join("play.url").to_string_lossy().into_owned();
        assert_eq!(parts(&apps::Link { target: link, dir: String::new() }), (String::new(), String::new()));
        // A Store game has no program, only its folder.
        let (found, folder) = parts(&apps::Link { target: String::new(), dir: dir.to_string_lossy().into_owned() });
        assert_eq!(found, "");
        assert_eq!(folder.to_lowercase(), dir.to_string_lossy().into_owned().to_lowercase());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn only_launches_through_a_shortcut_are_repaired() {
        let mut broken = Game { source: "custom".into(), launch: Launch::uri("shell:AppsFolder\\One!App"), ..Default::default() };
        let direct = Game { source: "custom".into(), exe: r"C:\Games\My\game.exe".into(), launch: Launch::exe(r"C:\Games\My\game.exe", &[]), ..Default::default() };
        // The broken entry says nothing yet: the repair tries, and finds nothing offline.
        assert!(!place(&mut broken));
        assert!(!repair(&mut vec![direct.clone()]));
        assert_eq!(direct.exe, r"C:\Games\My\game.exe");
    }

    #[test]
    fn an_app_among_the_games_is_never_a_launch() {
        // Both kinds of app open with `open_app`: Start menu ones and Vela's own.
        assert!(is_app(&Game { launch: Launch::uri("shell:AppsFolder\\One!App"), ..Default::default() }));
        assert!(is_app(&Game { launch: Launch::uri("vela:web:youtube"), ..Default::default() }));
        // A store game, a program and an empty launch are games, or nothing.
        for launch in [Launch::uri("steam://rungameid/10"), Launch::exe(r"C:\Games\My\game.exe", &[]), Launch::uri("")] {
            assert!(!is_app(&Game { launch, ..Default::default() }));
        }
    }

    #[test]
    fn opening_an_app_moves_its_game_to_the_front() {
        let mut list = vec![
            Game { id: "custom:one".into(), launch: Launch::uri("shell:AppsFolder\\One!App"), ..Default::default() },
            Game { id: "steam:1".into(), launch: Launch::uri("steam://rungameid/10"), ..Default::default() },
        ];
        assert!(marked(&mut list, "One!App", 5));
        assert_eq!((list[0].used, list[1].used), (5, 0));
        // An app no game was made from changes nothing.
        assert!(!marked(&mut list, "Other!App", 6));
        assert_eq!(list[0].used, 5);
    }
}
