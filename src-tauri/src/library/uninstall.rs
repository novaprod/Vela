//! Uninstalling a game: always through its store or its own uninstaller, never
//! by deleting folders. What to do is decided by plain functions, so the rules
//! can be tried without Windows.

use super::{normal, others, Game};
use serde::Serialize;
use std::path::Path;
use winreg::{enums::*, RegKey};

/// What Vela will do once the player has confirmed.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Plan {
    /// Steam opens its own uninstall and asks there.
    Steam { target: String },
    /// Epic has no uninstall link: its library opens and the player finishes there.
    Epic { target: String },
    /// GOG Galaxy opens the game's page and the player finishes there.
    Gog { target: String },
    /// Runs a program: the game's own uninstaller or the one Windows lists.
    Run { program: String, args: String },
    /// Nothing safe was found.
    None,
}

/// A program from Windows' list of installed programs, kept plain for tests.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Entry {
    pub name: String,
    pub dir: String,
    pub uninstall: String,
    pub quiet: String,
}

/// What the PC adds to a game: the store tools and Windows' list.
#[derive(Clone, Debug, Default)]
pub struct Facts {
    pub galaxy: bool,
    pub own_uninstaller: Option<String>,
    pub entries: Vec<Entry>,
}

/// Steam's own uninstall link for a game id such as `steam:570`.
pub fn steam_uri(id: &str) -> Option<String> {
    let app = id.strip_prefix("steam:")?;
    (!app.is_empty() && app.bytes().all(|b| b.is_ascii_digit())).then(|| format!("steam://uninstall/{app}"))
}

/// The Epic launcher's apps page opens its library; there is no public
/// uninstall link, so the player finishes there.
pub fn epic_uri() -> &'static str {
    "com.epicgames.launcher://apps"
}

/// GOG Galaxy's page for a game id such as `gog:12345`.
pub fn gog_uri(id: &str) -> Option<String> {
    let game = id.strip_prefix("gog:")?;
    (!game.is_empty() && game.chars().all(|c| c.is_ascii_alphanumeric())).then(|| format!("goggalaxy://openGameView/{game}"))
}

/// The uninstaller a GOG game keeps in its own folder.
pub fn gog_uninstaller(dir: &str) -> Option<String> {
    let dir = dir.trim().trim_matches('"');
    if dir.is_empty() {
        return None;
    }
    Some(Path::new(dir).join("unins000.exe").to_string_lossy().into_owned())
}

/// Takes a Windows command line apart into its program and arguments, keeping
/// a quoted path with spaces whole.
pub fn split_command(line: &str) -> Option<(String, String)> {
    let line = line.trim();
    if line.is_empty() {
        return None;
    }
    if let Some(rest) = line.strip_prefix('"') {
        let end = rest.find('"')?;
        let program = rest[..end].trim();
        return (!program.is_empty()).then(|| (program.to_string(), rest[end + 1..].trim().to_string()));
    }
    let cut = line.find(char::is_whitespace).unwrap_or(line.len());
    // Registry commands are not always quoted: the program ends at its `.exe`.
    let lower = line.to_ascii_lowercase();
    let end = lower.find(".exe").map(|at| at + 4).filter(|&end| line[end..].chars().next().is_none_or(char::is_whitespace)).unwrap_or(cut);
    Some((line[..end].trim().to_string(), line[end..].trim().to_string()))
}

/// The command Windows gives for an entry: the normal uninstaller, so the
/// player sees its steps, or the quiet one when that is all there is.
pub fn entry_command(entry: &Entry) -> Option<(String, String)> {
    split_command(&entry.uninstall).or_else(|| split_command(&entry.quiet))
}

/// The folder an entry installs to: its `InstallLocation`, or the folder of
/// its uninstaller program when Windows does not give one.
pub fn entry_dir(entry: &Entry) -> String {
    let listed = normal(entry.dir.trim().trim_matches('"'));
    if listed.len() > 3 {
        return listed;
    }
    let line = if entry.uninstall.trim().is_empty() { &entry.quiet } else { &entry.uninstall };
    let Some((program, _)) = split_command(line) else { return String::new() };
    let parent = Path::new(&program).parent().map(|p| normal(&p.to_string_lossy())).unwrap_or_default();
    (parent.len() > 3).then_some(parent).unwrap_or_default()
}

/// Vela itself and the store launchers are never uninstalled from here.
pub fn protected(name: &str) -> bool {
    let name = name.trim().to_lowercase();
    if name == "vela" || name.starts_with("vela ") {
        return true;
    }
    [
        "steam", "epic games launcher", "gog galaxy", "ea app", "origin", "ubisoft connect", "uplay", "battle.net",
        "blizzard battle.net", "riot client", "rockstar games launcher", "roblox player", "roblox studio", "minecraft launcher",
    ]
    .contains(&name.as_str())
}

/// Windows' entry for a game folder, ignoring case, slashes and trailing
/// separators. Protected programs and entries with nothing to run never match.
pub fn entry_for<'a>(entries: &'a [Entry], dir: &str) -> Option<&'a Entry> {
    let want = normal(dir.trim().trim_matches('"'));
    if want.len() <= 3 {
        return None;
    }
    entries.iter().find(|e| !protected(&e.name) && entry_dir(e) == want && entry_command(e).is_some())
}

/// What to do for a game, given what the PC knows.
pub fn plan(game: &Game, facts: &Facts) -> Plan {
    match game.source.as_str() {
        "steam" => steam_uri(&game.id).map(|target| Plan::Steam { target }).unwrap_or(Plan::None),
        "epic" if game.id.starts_with("epic:") => Plan::Epic { target: epic_uri().into() },
        "epic" => Plan::None,
        "gog" => {
            if facts.galaxy {
                gog_uri(&game.id).map(|target| Plan::Gog { target }).unwrap_or(Plan::None)
            } else {
                facts.own_uninstaller.clone().map(|program| Plan::Run { program, args: String::new() }).unwrap_or(Plan::None)
            }
        }
        _ => entry_for(&facts.entries, &game.dir).and_then(entry_command).map(|(program, args)| Plan::Run { program, args }).unwrap_or(Plan::None),
    }
}

/// Looks at this PC and decides what to do for a game.
pub fn for_game(game: &Game) -> Plan {
    let facts = Facts {
        galaxy: others::gog_installed(),
        own_uninstaller: gog_uninstaller(&game.dir).filter(|p| Path::new(p).is_file()),
        entries: installed_entries(),
    };
    plan(game, &facts)
}

/// Every program Windows lists as installed, for both views and both users.
pub fn installed_entries() -> Vec<Entry> {
    const PATH: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall";
    let mut out = Vec::new();
    for (root, view) in [
        (HKEY_LOCAL_MACHINE, KEY_WOW64_32KEY),
        (HKEY_LOCAL_MACHINE, KEY_WOW64_64KEY),
        (HKEY_CURRENT_USER, KEY_WOW64_64KEY),
        (HKEY_CURRENT_USER, KEY_WOW64_32KEY),
    ] {
        let Ok(list) = RegKey::predef(root).open_subkey_with_flags(PATH, KEY_READ | view) else { continue };
        for key in list.enum_keys().flatten() {
            let Ok(app) = list.open_subkey_with_flags(&key, KEY_READ | view) else { continue };
            let get = |value: &str| app.get_value::<String, _>(value).unwrap_or_default().trim().to_string();
            // Parts of Windows itself and updates are not for the player to remove.
            let system: u32 = app.get_value("SystemComponent").unwrap_or(0);
            let name = get("DisplayName");
            if name.is_empty() || system != 0 || protected(&name) {
                continue;
            }
            out.push(Entry {
                name,
                dir: get("InstallLocation").trim_matches('"').to_string(),
                uninstall: get("UninstallString"),
                quiet: get("QuietUninstallString"),
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game(source: &str, id: &str, dir: &str) -> Game {
        Game { source: source.into(), id: id.into(), dir: dir.into(), ..Default::default() }
    }

    fn entry(name: &str, dir: &str, uninstall: &str, quiet: &str) -> Entry {
        Entry { name: name.into(), dir: dir.into(), uninstall: uninstall.into(), quiet: quiet.into() }
    }

    #[test]
    fn steam_opens_its_own_uninstall_and_stops_bad_ids() {
        let facts = Facts::default();
        assert_eq!(plan(&game("steam", "steam:570", ""), &facts), Plan::Steam { target: "steam://uninstall/570".into() });
        assert_eq!(plan(&game("steam", "steam:", ""), &facts), Plan::None);
        assert_eq!(plan(&game("steam", "steam:12x", ""), &facts), Plan::None);
    }

    #[test]
    fn epic_opens_the_library_not_a_launch() {
        assert_eq!(plan(&game("epic", "epic:NeonCourier", ""), &Facts::default()), Plan::Epic { target: "com.epicgames.launcher://apps".into() });
        assert!(!epic_uri().contains("action=launch"));
        assert_eq!(plan(&game("epic", "other:1", ""), &Facts::default()), Plan::None);
    }

    #[test]
    fn gog_uses_galaxy_or_its_own_uninstaller() {
        let dir = r"C:\Games\Tidebreak";
        let galaxy = Facts { galaxy: true, own_uninstaller: Some(r"C:\Games\Tidebreak\unins000.exe".into()), ..Default::default() };
        assert_eq!(plan(&game("gog", "gog:12345", dir), &galaxy), Plan::Gog { target: "goggalaxy://openGameView/12345".into() });
        let own = Facts { galaxy: false, own_uninstaller: Some(r"C:\Games\Tidebreak\unins000.exe".into()), ..Default::default() };
        assert_eq!(plan(&game("gog", "gog:12345", dir), &own), Plan::Run { program: r"C:\Games\Tidebreak\unins000.exe".into(), args: String::new() });
        assert_eq!(plan(&game("gog", "gog:12345", dir), &Facts::default()), Plan::None);
        assert_eq!(plan(&game("gog", "gog:", dir), &galaxy), Plan::None);
        let unins = gog_uninstaller(dir).unwrap();
        assert!(unins.ends_with("unins000.exe"));
        assert_eq!(gog_uninstaller(""), None);
    }

    #[test]
    fn registry_match_ignores_case_slashes_and_trailing_separators() {
        let entries = vec![entry("Other Game", r"C:\Games\Other", r#""C:\Games\Other\unins000.exe""#, "")];
        let facts = Facts { entries, ..Default::default() };
        assert_eq!(plan(&game("custom", "custom:x", r"C:\Games\Other"), &facts), Plan::Run { program: r"C:\Games\Other\unins000.exe".into(), args: String::new() });
        assert_eq!(plan(&game("custom", "custom:x", r"c:/games/other/"), &facts), Plan::Run { program: r"C:\Games\Other\unins000.exe".into(), args: String::new() });
        assert_eq!(plan(&game("custom", "custom:x", r"C:\Games\Different"), &facts), Plan::None);
        assert_eq!(plan(&game("custom", "custom:x", ""), &facts), Plan::None);
    }

    #[test]
    fn folder_can_come_from_the_uninstaller_program() {
        let entries = vec![entry("Some Game", "", r#""C:\Program Files\Some Game\unins000.exe" /SILENT"#, "")];
        let facts = Facts { entries, ..Default::default() };
        assert_eq!(plan(&game("ubisoft", "ubisoft:1", r"C:\Program Files\Some Game"), &facts), Plan::Run {
            program: r"C:\Program Files\Some Game\unins000.exe".into(),
            args: "/SILENT".into(),
        });
        // A bare program has no folder of its own to match.
        let bare = vec![entry("Some Game", "", "MsiExec.exe /I{ABC}", "")];
        assert_eq!(plan(&game("custom", "custom:x", r"C:\Games\Some Game"), &Facts { entries: bare, ..Default::default() }), Plan::None);
    }

    #[test]
    fn vela_and_store_launchers_are_never_matched() {
        let dir = r"C:\Program Files\Vela";
        let entries = vec![
            entry("Vela", dir, r#""C:\Program Files\Vela\uninstall.exe""#, ""),
            entry("Steam", dir, r#""C:\Program Files\Steam\uninstall.exe""#, ""),
            entry("Epic Games Launcher", dir, r#""C:\Program Files\Epic\uninstall.exe""#, ""),
            entry("GOG Galaxy", dir, r#""C:\Program Files\GOG\uninstall.exe""#, ""),
        ];
        let facts = Facts { entries, ..Default::default() };
        assert_eq!(plan(&game("custom", "custom:vela", dir), &facts), Plan::None);
        for name in ["Vela", "Vela 1.2.0", "Steam", "Epic Games Launcher", "GOG Galaxy", "EA app", "Ubisoft Connect", "Battle.net", "Riot Client"] {
            assert!(protected(name), "{name}");
        }
        // A name that merely holds the word is not Vela itself.
        assert!(!protected("Space Vela 2"));
    }

    #[test]
    fn uninstaller_commands_keep_paths_and_arguments() {
        assert_eq!(split_command(r#""C:\Program Files\Game\unins000.exe" /SILENT"#), Some((r"C:\Program Files\Game\unins000.exe".into(), "/SILENT".into())));
        assert_eq!(split_command(r#""C:\Program Files\Game\unins000.exe""#), Some((r"C:\Program Files\Game\unins000.exe".into(), String::new())));
        assert_eq!(split_command(r"C:\Program Files\Game\unins000.exe /VERYSILENT"), Some((r"C:\Program Files\Game\unins000.exe".into(), "/VERYSILENT".into())));
        assert_eq!(split_command("MsiExec.exe /I{ABC}"), Some(("MsiExec.exe".into(), "/I{ABC}".into())));
        assert_eq!(split_command("   "), None);
        assert_eq!(split_command(r#""C:\Unclosed"#), None);
    }

    #[test]
    fn normal_uninstaller_is_preferred_and_quiet_is_the_fallback() {
        let both = entry("Game", r"C:\Game", r#""C:\Game\unins000.exe" /S"#, r#""C:\Game\unins000.exe" /Q"#);
        assert_eq!(entry_command(&both), Some((r"C:\Game\unins000.exe".into(), "/S".into())));
        let quiet = entry("Game", r"C:\Game", "", r#""C:\Game\unins000.exe" /Q"#);
        assert_eq!(entry_command(&quiet), Some((r"C:\Game\unins000.exe".into(), "/Q".into())));
        assert_eq!(entry_command(&entry("Game", r"C:\Game", "", "")), None);
    }
}
