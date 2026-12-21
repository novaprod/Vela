//! Launchers that only need a few lines each.

use super::{guess_exe, has_files, installed_programs, reg_key, reg_str, Game, Launch};
use std::{
    fs,
    path::{Path, PathBuf},
};
use winreg::enums::*;

fn local(path: &str) -> PathBuf {
    PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default()).join(path)
}

fn text(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

// ---- GOG --------------------------------------------------------------------

pub fn gog_installed() -> bool {
    reg_str(HKEY_LOCAL_MACHINE, r"SOFTWARE\GOG.com\GalaxyClient\paths", "client").is_some()
}

pub fn gog() -> Vec<Game> {
    let Some(list) = reg_key(HKEY_LOCAL_MACHINE, r"SOFTWARE\GOG.com\Games") else { return vec![] };
    list.enum_keys()
        .flatten()
        .filter_map(|id| {
            let app = list.open_subkey(&id).ok()?;
            let get = |k: &str| app.get_value::<String, _>(k).unwrap_or_default();
            let exe = PathBuf::from(get("exe"));
            let depends = get("dependsOn");
            // Entries that depend on another game are add-ons.
            if get("gameName").is_empty() || !depends.is_empty() || !exe.is_file() {
                return None;
            }
            let params = get("launchParam");
            let args: Vec<&str> = params.split_whitespace().collect();
            Some(Game {
                id: format!("gog:{id}"),
                title: get("gameName"),
                source: "gog".into(),
                dir: get("path"),
                exe: text(&exe),
                launch: Launch::exe(&exe, &args),
                ..Default::default()
            })
        })
        .collect()
}

// ---- EA ---------------------------------------------------------------------

pub fn ea_installed() -> bool {
    reg_str(HKEY_LOCAL_MACHINE, r"SOFTWARE\Electronic Arts\EA Desktop", "InstallLocation").is_some()
        || reg_str(HKEY_LOCAL_MACHINE, r"SOFTWARE\Electronic Arts\EA Desktop", "DesktopAppPath").is_some()
}

pub fn ea() -> Vec<Game> {
    let mut out: Vec<Game> = vec![];
    for group in [r"SOFTWARE\EA Games", r"SOFTWARE\Electronic Arts", r"SOFTWARE\Respawn", r"SOFTWARE\BioWare", r"SOFTWARE\Maxis"] {
        let Some(list) = reg_key(HKEY_LOCAL_MACHINE, group) else { continue };
        for key in list.enum_keys().flatten() {
            let Ok(app) = list.open_subkey(&key) else { continue };
            let get = |k: &str| app.get_value::<String, _>(k).unwrap_or_default();
            let dir = PathBuf::from(get("Install Dir"));
            if !dir.is_absolute() || !dir.join("__Installer").is_dir() {
                continue;
            }
            let Some(exe) = guess_exe(&dir) else { continue };
            let title = Some(get("DisplayName")).filter(|t| !t.is_empty()).unwrap_or_else(|| key.clone());
            let manifest = fs::read(dir.join(r"__Installer\installerdata.xml")).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
            let content = manifest.split("<contentID>").nth(1).and_then(|s| s.split('<').next()).map(str::trim).unwrap_or_default();
            out.push(Game {
                id: format!("ea:{}", key.to_lowercase()),
                title: title.replace(['™', '®'], ""),
                source: "ea".into(),
                dir: text(&dir),
                exe: text(&exe),
                launch: if content.is_empty() { Launch::exe(&exe, &[]) } else { Launch::uri(format!("origin2://game/launch?offerIds={content}")) },
                ..Default::default()
            });
        }
    }
    out
}

// ---- Battle.net ---------------------------------------------------------------

const BLIZZARD: &[(&str, &str)] = &[
    ("overwatch", "Pro"),
    ("world of warcraft classic", "WoWC"),
    ("world of warcraft", "WoW"),
    ("diablo iv", "Fen"),
    ("diablo iii", "D3"),
    ("diablo ii: resurrected", "OSI"),
    ("diablo immortal", "ANBS"),
    ("hearthstone", "WTCG"),
    ("starcraft ii", "S2"),
    ("starcraft", "S1"),
    ("heroes of the storm", "Hero"),
    ("warcraft iii", "W3"),
    ("call of duty", "AUKS"),
];

fn battlenet_exe() -> Option<PathBuf> {
    installed_programs().into_iter().find(|p| p.name == "Battle.net").map(|p| Path::new(&p.dir).join("Battle.net.exe")).filter(|p| p.is_file())
}

pub fn battlenet_installed() -> bool {
    battlenet_exe().is_some()
}

pub fn battlenet() -> Vec<Game> {
    let Some(client) = battlenet_exe() else { return vec![] };
    installed_programs()
        .into_iter()
        .filter(|p| p.publisher.contains("Blizzard") || p.publisher.contains("Activision"))
        .filter_map(|p| {
            let name = p.name.to_lowercase();
            let code = BLIZZARD.iter().find(|(n, _)| name.starts_with(n))?.1;
            let dir = PathBuf::from(&p.dir);
            let exe = guess_exe(&dir)?;
            Some(Game {
                id: format!("battlenet:{code}"),
                title: p.name,
                source: "battlenet".into(),
                dir: text(&dir),
                exe: text(&exe),
                launch: Launch::exe(&client, &[&format!("--exec=launch {code}")]),
                ..Default::default()
            })
        })
        .collect()
}

// ---- Riot -------------------------------------------------------------------

fn riot_client() -> Option<PathBuf> {
    let file = PathBuf::from(std::env::var("ProgramData").ok()?).join(r"Riot Games\RiotClientInstalls.json");
    let data: serde_json::Value = serde_json::from_slice(&fs::read(file).ok()?).ok()?;
    ["rc_default", "rc_live"].iter().filter_map(|k| data[*k].as_str()).map(|p| PathBuf::from(p.replace('/', "\\"))).find(|p| p.is_file())
}

pub fn riot_installed() -> bool {
    riot_client().is_some()
}

pub fn riot() -> Vec<Game> {
    let Some(client) = riot_client() else { return vec![] };
    installed_programs()
        .into_iter()
        .filter_map(|p| {
            let (product, line) = p.key.strip_prefix("Riot Game ")?.split_once('.')?;
            if line.is_empty() {
                return None;
            }
            let dir = PathBuf::from(p.dir.replace('/', "\\"));
            let exe = guess_exe(&dir)?;
            Some(Game {
                id: format!("riot:{product}"),
                title: p.name.clone(),
                source: "riot".into(),
                dir: text(&dir),
                exe: text(&exe),
                launch: Launch::exe(&client, &[&format!("--launch-product={product}"), &format!("--launch-patchline={line}")]),
                ..Default::default()
            })
        })
        .collect()
}

// ---- Rockstar ---------------------------------------------------------------

pub fn rockstar_installed() -> bool {
    reg_str(HKEY_LOCAL_MACHINE, r"SOFTWARE\Rockstar Games\Launcher", "InstallFolder").is_some()
}

pub fn rockstar() -> Vec<Game> {
    installed_programs()
        .into_iter()
        .filter(|p| p.publisher == "Rockstar Games" && !["Launcher", "SDK", "Social Club"].iter().any(|x| p.name.contains(x)))
        .filter_map(|p| {
            let dir = PathBuf::from(&p.dir);
            // "PlayGTAV.exe" signs in through the launcher, the game program alone does not.
            let exe = fs::read_dir(&dir)
                .ok()?
                .flatten()
                .map(|e| e.path())
                .find(|f| f.file_name().is_some_and(|n| n.to_string_lossy().to_lowercase().starts_with("play")) && f.extension().is_some_and(|e| e == "exe"))
                .or_else(|| guess_exe(&dir))?;
            Some(Game {
                id: format!("rockstar:{}", p.key.to_lowercase()),
                title: p.name,
                source: "rockstar".into(),
                dir: text(&dir),
                exe: text(&exe),
                launch: Launch::exe(&exe, &[]),
                ..Default::default()
            })
        })
        .collect()
}

// ---- Roblox -------------------------------------------------------------------

fn roblox_exe() -> Option<PathBuf> {
    let mut found: Vec<PathBuf> = [local(r"Roblox\Versions"), PathBuf::from(r"C:\Program Files (x86)\Roblox\Versions")]
        .iter()
        .filter_map(|d| fs::read_dir(d).ok())
        .flat_map(|d| d.flatten().map(|e| e.path().join("RobloxPlayerBeta.exe")))
        .filter(|p| p.is_file())
        .collect();
    found.sort_by_key(|p| fs::metadata(p).and_then(|m| m.modified()).ok());
    found.pop()
}

pub fn roblox_installed() -> bool {
    roblox_exe().is_some()
}

pub fn roblox() -> Vec<Game> {
    let Some(exe) = roblox_exe() else { return vec![] };
    vec![Game {
        id: "roblox:player".into(),
        title: "Roblox".into(),
        source: "roblox".into(),
        dir: exe.parent().map(text).unwrap_or_default(),
        launch: Launch::exe(&exe, &[]),
        exe: text(&exe),
        ..Default::default()
    }]
}

// ---- Minecraft ----------------------------------------------------------------

fn minecraft_exe() -> Option<PathBuf> {
    [
        r"C:\XboxGames\Minecraft Launcher\Content\Minecraft.exe",
        r"C:\Program Files (x86)\Minecraft Launcher\MinecraftLauncher.exe",
        r"C:\Program Files\Minecraft Launcher\MinecraftLauncher.exe",
    ]
    .iter()
    .map(PathBuf::from)
    .find(|p| p.is_file())
}

pub fn minecraft_installed() -> bool {
    minecraft_exe().is_some()
}

pub fn minecraft() -> Vec<Game> {
    let Some(exe) = minecraft_exe() else { return vec![] };
    let dir = exe.parent().map(Path::to_path_buf).unwrap_or_default();
    // The Xbox app lists it too when it installed it.
    if !has_files(&dir) || dir.join("MicrosoftGame.config").is_file() {
        return vec![];
    }
    vec![Game {
        id: "minecraft:launcher".into(),
        title: "Minecraft".into(),
        source: "minecraft".into(),
        dir: text(&dir),
        launch: Launch::exe(&exe, &[]),
        exe: text(&exe),
        ..Default::default()
    }]
}
