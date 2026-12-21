//! Finds installed games. Every launcher has its own file and returns a plain
//! list of `Game`. Nothing here needs an account, a password or an API key.

pub mod art;
mod epic;
pub mod info;
pub mod live;
pub mod install;
mod others;
mod steam;
mod ubisoft;
pub mod uninstall;
pub mod vdf;
mod xbox;

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use winreg::{enums::*, RegKey, HKEY};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Launch {
    /// A link handled by a launcher, such as `steam://rungameid/10`.
    Uri { target: String },
    Exe {
        target: String,
        #[serde(default)]
        args: Vec<String>,
        #[serde(default)]
        cwd: Option<String>,
        #[serde(default)]
        env: Vec<(String, String)>,
    },
}

impl Launch {
    pub fn uri(target: impl Into<String>) -> Self {
        Launch::Uri { target: target.into() }
    }
    /// The app this opens, with the id the Apps screen knows it by: a Start menu
    /// entry, or one of Vela's own web apps ("web:name").
    pub fn app(&self) -> &str {
        match self {
            Launch::Uri { target } => target.strip_prefix("shell:AppsFolder\\").or_else(|| target.strip_prefix("vela:")).unwrap_or(""),
            _ => "",
        }
    }
    pub fn exe(target: impl AsRef<Path>, args: &[&str]) -> Self {
        let path = target.as_ref();
        Launch::Exe {
            target: path.to_string_lossy().into_owned(),
            args: args.iter().map(|a| a.to_string()).collect(),
            cwd: path.parent().map(|p| p.to_string_lossy().into_owned()),
            env: vec![],
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Game {
    pub id: String,
    pub title: String,
    pub source: String,
    pub dir: String,
    /// Main program, when known. Used for the icon and to spot the process.
    pub exe: String,
    pub launch: Launch,
    pub art: art::Art,
    pub color: String,
    /// Minutes reported by the launcher itself, before Vela started counting.
    pub launcher_minutes: u64,
    /// Unix seconds.
    pub launcher_last: u64,
    /// When an app was put among the games or last opened; it only keeps its place near the front.
    pub used: u64,
    /// A Store-packaged app, not a game: no online art, only its own icon.
    pub app: bool,
    /// False when the game is owned but not installed on this PC.
    pub installed: bool,
    /// Link that opens its store on the game, when it is not installed here.
    pub install: String,
}

impl Default for Game {
    fn default() -> Self {
        Self {
            id: String::new(),
            title: String::new(),
            source: String::new(),
            dir: String::new(),
            exe: String::new(),
            launch: Launch::uri(""),
            art: Default::default(),
            color: String::new(),
            launcher_minutes: 0,
            launcher_last: 0,
            used: 0,
            app: false,
            installed: true,
            install: String::new(),
        }
    }
}

/// A Store-packaged Start menu app (its id has `!`) whose package folder has
/// no game config is an app, not a game.
pub fn packaged_app(launch: &Launch, dir: &Path) -> bool {
    launch.app().contains('!') && !xbox::is_game_folder(dir)
}

#[derive(Clone, Debug, Serialize)]
pub struct Launcher {
    pub id: &'static str,
    pub name: &'static str,
    pub installed: bool,
    pub games: usize,
    /// Official download page, offered when the launcher is missing.
    pub url: &'static str,
}

type Finder = fn() -> Vec<Game>;

const SOURCES: &[(&str, &str, &str, Finder, fn() -> bool)] = &[
    ("steam", "Steam", "https://store.steampowered.com/about/", steam::games, steam::installed),
    ("epic", "Epic Games", "https://store.epicgames.com/download", epic::games, epic::installed),
    ("xbox", "Xbox", "https://www.xbox.com/apps/xbox-app-for-pc", xbox::games, xbox::installed),
    ("gog", "GOG", "https://www.gog.com/galaxy", others::gog, others::gog_installed),
    ("ubisoft", "Ubisoft Connect", "https://www.ubisoft.com/ubisoft-connect/download", ubisoft::games, ubisoft::installed),
    ("ea", "EA app", "https://www.ea.com/ea-app", others::ea, others::ea_installed),
    ("battlenet", "Battle.net", "https://download.battle.net/", others::battlenet, others::battlenet_installed),
    ("riot", "Riot Games", "https://www.riotgames.com/", others::riot, others::riot_installed),
    ("rockstar", "Rockstar Games", "https://socialclub.rockstargames.com/rockstar-games-launcher", others::rockstar, others::rockstar_installed),
    ("roblox", "Roblox", "https://www.roblox.com/download", others::roblox, others::roblox_installed),
    ("minecraft", "Minecraft", "https://www.minecraft.net/download", others::minecraft, others::minecraft_installed),
];

/// Scans every enabled source. `progress` is called as each one finishes.
pub fn scan(disabled: &[String], mut progress: impl FnMut(&Launcher, &[Game])) -> (Vec<Game>, Vec<Launcher>) {
    let found: Vec<(Launcher, Vec<Game>)> = std::thread::scope(|scope| {
        let jobs: Vec<_> = SOURCES
            .iter()
            .map(|&(id, name, url, find, installed)| {
                let off = disabled.iter().any(|d| d == id);
                scope.spawn(move || {
                    let games = if off { vec![] } else { find() };
                    let launcher = Launcher { id, name, url, installed: installed() || !games.is_empty(), games: games.len() };
                    (launcher, games)
                })
            })
            .collect();
        jobs.into_iter().filter_map(|j| j.join().ok()).collect()
    });
    let mut games: Vec<Game> = vec![];
    let mut launchers = vec![];
    // Riot games bought on Epic are only a small installer there. The real copy,
    // if there is one, is in Riot's own list.
    for (mut launcher, mut list) in found {
        if launcher.id == "epic" {
            list.retain(|g| !is_riot_title(&g.title));
        }
        // The same copy can be listed by two launchers.
        list.retain(|g| !games.iter().any(|k| same_game(k, g)));
        launcher.games = list.len();
        progress(&launcher, &list);
        games.append(&mut list);
        launchers.push(launcher);
    }
    games.sort_by_key(|g| g.title.to_lowercase());
    (games, launchers)
}

#[derive(Default, Serialize, Debug, PartialEq)]
pub struct Update {
    pub update: &'static str,
    pub progress: Option<u64>,
}

pub fn update(game: &Game) -> Update {
    match game.id.split_once(':') {
        Some(("steam", id)) if !game.dir.is_empty() => steam::update(id, Path::new(&game.dir)),
        Some(("epic", app)) => epic::update(app),
        _ => Update::default(),
    }
}

fn is_riot_title(title: &str) -> bool {
    ["valorant", "league of legends", "teamfight tactics", "legends of runeterra"].contains(&title.to_lowercase().as_str())
}

fn same_game(a: &Game, b: &Game) -> bool {
    a.id == b.id || (!a.dir.is_empty() && normal(&a.dir) == normal(&b.dir))
}

pub fn normal(path: &str) -> String {
    path.replace('/', "\\").trim_end_matches('\\').to_lowercase()
}

pub fn has_files(dir: &Path) -> bool {
    std::fs::read_dir(dir).is_ok_and(|mut d| d.next().is_some())
}

// ---- registry helpers -------------------------------------------------------

pub(crate) fn reg_key(root: HKEY, path: &str) -> Option<RegKey> {
    let root = RegKey::predef(root);
    root.open_subkey_with_flags(path, KEY_READ | KEY_WOW64_32KEY)
        .or_else(|_| root.open_subkey_with_flags(path, KEY_READ | KEY_WOW64_64KEY))
        .ok()
}

pub(crate) fn reg_str(root: HKEY, path: &str, value: &str) -> Option<String> {
    let v: String = reg_key(root, path)?.get_value(value).ok()?;
    (!v.trim().is_empty()).then(|| v.trim().to_string())
}

#[derive(Clone, Debug)]
pub(crate) struct Installed {
    pub key: String,
    pub name: String,
    pub publisher: String,
    pub dir: String,
}

/// Windows' own list of installed programs.
pub(crate) fn installed_programs() -> Vec<Installed> {
    const PATH: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall";
    let mut out: Vec<Installed> = vec![];
    for (root, view) in [
        (HKEY_LOCAL_MACHINE, KEY_WOW64_32KEY),
        (HKEY_LOCAL_MACHINE, KEY_WOW64_64KEY),
        (HKEY_CURRENT_USER, KEY_WOW64_64KEY),
    ] {
        let Ok(list) = RegKey::predef(root).open_subkey_with_flags(PATH, KEY_READ | view) else { continue };
        for key in list.enum_keys().flatten() {
            let Ok(app) = list.open_subkey_with_flags(&key, KEY_READ | view) else { continue };
            let get = |v: &str| app.get_value::<String, _>(v).unwrap_or_default().trim().trim_matches('"').to_string();
            let name = get("DisplayName");
            if name.is_empty() || out.iter().any(|o| o.key == key) {
                continue;
            }
            out.push(Installed { key, name, publisher: get("Publisher"), dir: get("InstallLocation") });
        }
    }
    out
}

/// Picks the program most likely to be the game: the biggest .exe near the top
/// of the folder that is not an installer, a crash reporter or a helper.
pub fn guess_exe(dir: &Path) -> Option<PathBuf> {
    fn walk(dir: &Path, depth: u8, best: &mut Option<(u64, PathBuf)>) {
        let Ok(entries) = std::fs::read_dir(dir) else { return };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(kind) = entry.file_type() else { continue };
            if kind.is_dir() && depth > 0 {
                walk(&path, depth - 1, best);
            } else if kind.is_file() && path.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe")) && !is_helper(&path) {
                let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
                if best.as_ref().is_none_or(|(s, _)| size > *s) {
                    *best = Some((size, path));
                }
            }
        }
    }
    let mut best = None;
    walk(dir, 3, &mut best);
    best.map(|(_, p)| p)
}

/// Programs that live in a game folder without being the game.
pub fn is_helper(path: &Path) -> bool {
    let name = path.file_stem().map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_default();
    [
        "unins", "setup", "install", "redist", "crash", "report", "helper", "dxwebsetup", "easyanticheat", "eac_",
        "battleye", "beservice", "prereq", "updater", "cefprocess", "subprocess", "webhelper", "dotnet", "vconsole",
    ]
    .iter()
    .any(|bad| name.contains(bad))
}

/// Games the player added by hand, stored next to Vela's settings.
pub fn custom(path: &Path) -> Vec<Game> {
    let mut list: Vec<Game> = crate::store::read_json(path).unwrap_or_default();
    list.retain(|g| !g.title.is_empty());
    for game in &mut list {
        game.source = "custom".into();
        if !game.id.starts_with("custom:") {
            game.id = format!("custom:{}", game.id);
        }
    }
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn helpers_are_not_games() {
        for bad in ["UnityCrashHandler64.exe", "unins000.exe", "vc_redist.x64.exe", "EasyAntiCheat_EOS_Setup.exe"] {
            assert!(is_helper(Path::new(bad)), "{bad}");
        }
        for good in ["Stumble Guys.exe", "RainbowSix.exe", "Steep.exe"] {
            assert!(!is_helper(Path::new(good)), "{good}");
        }
    }

    #[test]
    fn same_folder_is_the_same_game() {
        let a = Game { id: "epic:1".into(), dir: "C:/Riot Games/VALORANT/".into(), ..Default::default() };
        let b = Game { id: "riot:v".into(), dir: r"c:\riot games\valorant".into(), ..Default::default() };
        assert!(same_game(&a, &b));
    }

    #[test]
    fn store_apps_without_a_game_config_are_apps() {
        let dir = std::env::temp_dir().join(format!("vela-packaged-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let app = Launch::uri("shell:AppsFolder\\Claude_pzs8sxrjxfjjc!Claude");
        let game = Launch::uri("shell:AppsFolder\\Studio.Nice_abc!Game");
        // A packaged id without a game config is an app.
        assert!(packaged_app(&app, &dir));
        // The same folder with a game config is a game.
        std::fs::write(dir.join("MicrosoftGame.config"), b"<Game/>").unwrap();
        assert!(!packaged_app(&game, &dir));
        // Classic shortcuts and other launches are never packaged apps.
        assert!(!packaged_app(&Launch::uri("shell:AppsFolder\\C:\\Games\\Thing.lnk"), &dir));
        assert!(!packaged_app(&Launch::uri("vela:web:youtube"), &dir));
        assert!(!packaged_app(&Launch::exe(r"C:\Games\Thing\Thing.exe", &[]), &dir));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    #[ignore = "prints what is installed on this computer"]
    fn show_library() {
        let (games, launchers) = scan(&[], |_, _| {});
        for l in launchers {
            println!("{:<16} installed={:<5} games={}", l.name, l.installed, l.games);
        }
        for g in games {
            println!("{:<34} {:<10} {:>5} min  {:?}\n    {}  {:?}", g.title, g.source, g.launcher_minutes, g.launch, g.dir, g.art);
        }
    }
}
