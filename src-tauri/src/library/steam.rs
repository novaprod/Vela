use super::{art, art::Art, has_files, reg_str, vdf, Game, Launch};
use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
};
use winreg::enums::*;

pub fn root() -> Option<PathBuf> {
    reg_str(HKEY_CURRENT_USER, r"Software\Valve\Steam", "SteamPath")
        .or_else(|| reg_str(HKEY_LOCAL_MACHINE, r"SOFTWARE\Valve\Steam", "InstallPath"))
        .map(|p| PathBuf::from(p.replace('/', "\\")))
        .filter(|p| p.join("steam.exe").is_file())
}

pub fn installed() -> bool {
    root().is_some()
}

pub fn games() -> Vec<Game> {
    let Some(root) = root() else { return vec![] };
    let played = play_time(&root);
    let mut out: Vec<Game> = vec![];
    for library in libraries(&root) {
        let apps = library.join("steamapps");
        let Ok(files) = fs::read_dir(&apps) else { continue };
        for file in files.flatten() {
            let name = file.file_name().to_string_lossy().to_lowercase();
            if !name.starts_with("appmanifest_") || !name.ends_with(".acf") {
                continue;
            }
            let Ok(text) = fs::read_to_string(file.path()) else { continue };
            let data = vdf::parse(&text);
            let Some(app) = data.get("AppState") else { continue };
            let (id, title) = (app.text("appid"), app.text("name"));
            let state: u32 = app.text("StateFlags").parse().unwrap_or(0);
            let dir = apps.join("common").join(app.text("installdir"));
            // 4 means "fully installed".
            if id.parse::<u32>().is_err() || state & 4 == 0 || app.text("installdir").is_empty() || is_tool(title) || !has_files(&dir) {
                continue;
            }
            if out.iter().any(|g| g.id == format!("steam:{id}")) {
                continue;
            }
            let (minutes, last) = played.get(id).copied().unwrap_or_default();
            out.push(Game {
                id: format!("steam:{id}"),
                title: title.to_string(),
                source: "steam".into(),
                dir: dir.to_string_lossy().into_owned(),
                launch: Launch::Exe {
                    target: root.join("steam.exe").to_string_lossy().into_owned(),
                    args: vec!["-silent".into(), "-applaunch".into(), id.into()],
                    cwd: Some(root.to_string_lossy().into_owned()),
                    env: vec![],
                },
                art: local_art(&root, id),
                launcher_minutes: minutes,
                launcher_last: last,
                ..Default::default()
            });
        }
    }
    out.extend(not_installed(&root, &played, &out));
    out
}

/// Games the account owns but has not put on this PC. The list of what it
/// owns stays on this machine; the names come from Steam's own public store,
/// the same place the covers do, so nothing needs an account or a key.
fn not_installed(root: &Path, played: &HashMap<String, (u64, u64)>, out: &[Game]) -> Vec<Game> {
    let ids = owned(root);
    let names = art::steam_names(&ids);
    let mut list = vec![];
    for id in ids {
        // Without a name from the store it is not a game the player would know.
        let Some(title) = names.get(&id).filter(|name| !is_tool(name)) else { continue };
        let key = format!("steam:{id}");
        if out.iter().any(|g| g.id == key) {
            continue;
        }
        let (minutes, last) = played.get(&id).copied().unwrap_or_default();
        list.push(Game {
            id: key,
            title: title.clone(),
            source: "steam".into(),
            launch: Launch::uri(""),
            art: local_art(root, &id),
            launcher_minutes: minutes,
            launcher_last: last,
            installed: false,
            install: format!("steam://install/{id}"),
            ..Default::default()
        });
    }
    list
}

/// Every id the account owns, from what Steam keeps on this PC.
fn owned(root: &Path) -> Vec<String> {
    let mut ids = config_ids(root);
    // Steam also keeps a picture folder for every game on the account.
    if let Ok(cache) = fs::read_dir(root.join(r"appcache\librarycache")) {
        for entry in cache.into_iter().flatten() {
            if let Some(id) = numeric_id(&entry.file_name().to_string_lossy()) {
                ids.push(id);
            }
        }
    }
    ids.sort();
    ids.dedup();
    ids
}

/// The ids in the account's own list, which covers every game it owns.
fn config_ids(root: &Path) -> Vec<String> {
    let mut ids = vec![];
    // The account that used Steam last has the clearest list; without one,
    // every account on this PC is read, as the hours already are.
    if let Some(user) = account(root) {
        if let Ok(text) = fs::read_to_string(root.join(format!(r"userdata\{user}\config\localconfig.vdf"))) {
            ids.extend(app_ids(&vdf::parse(&text)));
        }
    }
    if ids.is_empty() {
        if let Ok(users) = fs::read_dir(root.join("userdata")) {
            for user in users.flatten() {
                if let Ok(text) = fs::read_to_string(user.path().join(r"config\localconfig.vdf")) {
                    ids.extend(app_ids(&vdf::parse(&text)));
                }
            }
        }
    }
    ids
}

/// The account that used Steam last, as the number naming its own folder.
fn account(root: &Path) -> Option<String> {
    let text = fs::read_to_string(root.join(r"config\loginusers.vdf")).ok()?;
    recent_user(&text).and_then(|id64| id3(&id64))
}

/// Reads who signed in last, from the text of loginusers.vdf.
fn recent_user(text: &str) -> Option<String> {
    vdf::parse(text)
        .get("users")?
        .entries()
        .find(|(_, user)| user.text("MostRecent") == "1")
        .map(|(id64, _)| id64.clone())
}

/// The number naming an account's own folder, from its full Steam id.
fn id3(id64: &str) -> Option<String> {
    id64.parse::<u64>().ok().and_then(|v| v.checked_sub(76561197960265728)).map(|n| n.to_string())
}

/// The game ids in one account's own list.
fn app_ids(data: &vdf::Vdf) -> Vec<String> {
    data.at(&["UserLocalConfigStore", "Software", "Valve", "Steam", "apps"])
        .map(|apps| apps.entries().filter_map(|(id, _)| numeric_id(id)).collect())
        .unwrap_or_default()
}

/// The text when it is only digits, as game ids are.
fn numeric_id(text: &str) -> Option<String> {
    (!text.is_empty() && text.chars().all(|c| c.is_ascii_digit())).then(|| text.to_string())
}

pub fn update(id: &str, dir: &Path) -> super::Update {
    let Some(apps) = dir.parent().and_then(Path::parent) else { return super::Update::default() };
    fs::read_to_string(apps.join(format!("appmanifest_{id}.acf"))).map(|text| pending(&text)).unwrap_or_default()
}

fn pending(manifest: &str) -> super::Update {
    let data = vdf::parse(manifest);
    let Some(app) = data.get("AppState") else { return super::Update::default() };
    let state: u32 = app.text("StateFlags").parse().unwrap_or(0);
    let (now, next) = (app.text("buildid"), app.text("TargetBuildID"));
    // 256 an update is running, 512 it is paused, 1048576 it is downloading; 2 one is needed.
    let update = if state & 512 == 0 && state & (256 | 1_048_576) != 0 {
        "updating"
    } else if state & (2 | 512) != 0 || (!now.is_empty() && !next.is_empty() && next != "0" && next != now) {
        "waiting"
    } else if state == 4 {
        "current"
    } else {
        ""
    };
    let progress = match (app.text("BytesDownloaded").parse::<u64>(), app.text("BytesToDownload").parse::<u64>()) {
        (Ok(done), Ok(total)) if update == "updating" && total > 0 => Some(done.min(total).saturating_mul(100) / total),
        _ => None,
    };
    super::Update { update, progress }
}

fn is_tool(title: &str) -> bool {
    let t = title.to_lowercase();
    t.is_empty()
        // "bootstrapper" and "steam client" are Steam's own programs, not games.
        || ["steamworks common", "proton ", "steam linux runtime", "steamvr", "dedicated server", "soundtrack", "bootstrapper", "steam client"]
            .iter()
            .any(|x| t.contains(x))
}

fn libraries(root: &Path) -> Vec<PathBuf> {
    let mut list = vec![root.to_path_buf()];
    if let Ok(text) = fs::read_to_string(root.join(r"steamapps\libraryfolders.vdf")) {
        let data = vdf::parse(&text);
        if let Some(folders) = data.get("libraryfolders") {
            for (_, folder) in folders.entries() {
                let path = PathBuf::from(folder.text("path"));
                if path.is_absolute() && !list.iter().any(|p| super::normal(&p.to_string_lossy()) == super::normal(&path.to_string_lossy())) {
                    list.push(path);
                }
            }
        }
    }
    list
}

/// Hours and last session that Steam keeps on this PC, as (minutes, unix time).
fn play_time(root: &Path) -> HashMap<String, (u64, u64)> {
    let mut out: HashMap<String, (u64, u64)> = HashMap::new();
    let Ok(users) = fs::read_dir(root.join("userdata")) else { return out };
    for user in users.flatten() {
        let Ok(bytes) = fs::read(user.path().join(r"config\localconfig.vdf")) else { continue };
        let data = vdf::parse(&String::from_utf8_lossy(&bytes));
        let Some(apps) = data.at(&["UserLocalConfigStore", "Software", "Valve", "Steam", "apps"]) else { continue };
        for (id, app) in apps.entries() {
            let minutes = app.text("Playtime").parse().unwrap_or(0);
            let last = app.text("LastPlayed").parse().unwrap_or(0);
            let slot = out.entry(id.clone()).or_default();
            *slot = (slot.0.max(minutes), slot.1.max(last));
        }
    }
    out
}

/// Artwork Steam has already downloaded. Newer clients put each picture in its
/// own hashed folder, older ones keep them side by side.
fn local_art(root: &Path, id: &str) -> Art {
    let base = root.join(r"appcache\librarycache").join(id);
    let mut files: Vec<PathBuf> = vec![];
    if let Ok(entries) = fs::read_dir(&base) {
        for path in entries.flatten().map(|e| e.path()) {
            if path.is_dir() {
                files.extend(fs::read_dir(&path).into_iter().flatten().flatten().map(|e| e.path()));
            } else {
                files.push(path);
            }
        }
    }
    let pick = |names: &[&str]| {
        names
            .iter()
            .find_map(|n| files.iter().find(|f| f.file_name().is_some_and(|x| x.eq_ignore_ascii_case(n))))
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default()
    };
    Art {
        cover: pick(&["library_600x900.jpg", "library_capsule.jpg", "library_600x900_2x.jpg"]),
        hero: pick(&["library_hero.jpg", "library_hero_2x.jpg"]),
        logo: pick(&["logo.png", "logo_2x.png"]),
        wide: pick(&["library_header.jpg", "header.jpg"]),
        icon: String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_who_used_steam_last() {
        let users = "\"users\"\n{\n\
            \"76561197960265728\" { \"AccountName\" \"a\" \"MostRecent\" \"0\" }\n\
            \"76561198012345678\" { \"AccountName\" \"b\" \"MostRecent\" \"1\" }\n\
        }";
        assert_eq!(recent_user(users).as_deref(), Some("76561198012345678"));
        // Without a most recent one, every account's own list is read instead.
        assert_eq!(recent_user("\"users\"\n{\n}"), None);
        assert_eq!(recent_user("\"users\"\n{\n\"76561197960265728\" { }\n}"), None);
    }

    #[test]
    fn turns_a_steam_id_into_its_folder_name() {
        assert_eq!(id3("76561198012345678").as_deref(), Some("52079950"));
        assert_eq!(id3("76561197960265727"), None);
        assert_eq!(id3("not a number"), None);
    }

    #[test]
    fn lists_the_ids_one_account_owns() {
        let config = "\"UserLocalConfigStore\"\n{\n\"Software\"\n{\n\"Valve\"\n{\n\"Steam\"\n{\n\"apps\"\n{\n\
            \"10\" { \"LastPlayed\" \"5\" }\n\
            \"abc\" { }\n\
            \"220\" { \"Playtime\" \"3\" }\n\
        }\n}\n}\n}\n}";
        // The list comes from a map, so only the ids themselves are promised.
        let mut ids = app_ids(&vdf::parse(config));
        ids.sort();
        assert_eq!(ids, ["10", "220"]);
        assert!(app_ids(&vdf::parse("\"UserLocalConfigStore\" { }")).is_empty());
        assert_eq!(numeric_id("570").as_deref(), Some("570"));
        assert_eq!(numeric_id("570.jpg"), None);
        assert_eq!(numeric_id(""), None);
    }

    #[test]
    #[ignore = "prints what this account owns but has not installed"]
    fn show_missing() {
        let root = root().expect("Steam is not installed");
        let ids = owned(&root);
        println!("{} ids owned", ids.len());
        for (id, name) in art::steam_names(&ids) {
            println!("{:<8} {}", id, name);
        }
    }

    #[test]
    fn tells_a_waiting_update_from_a_running_one() {
        let manifest = |state: u32, next: &str| format!("\"AppState\"\n{{\n\"appid\" \"10\"\n\"StateFlags\" \"{state}\"\n\"buildid\" \"100\"\n\"TargetBuildID\" \"{next}\"\n}}");
        assert_eq!(pending(&manifest(4, "100")).update, "current");
        assert_eq!(pending(&manifest(4, "0")).update, "current");
        assert_eq!(pending(&manifest(4, "101")).update, "waiting");
        assert_eq!(pending(&manifest(6, "101")).update, "waiting");
        assert_eq!(pending(&manifest(4 | 2 | 256 | 1_048_576, "101")).update, "updating");
        assert_eq!(pending(&manifest(4 | 2 | 512, "101")).update, "waiting");
        assert_eq!(pending("not a manifest").update, "");
        assert_eq!(pending(&manifest(0, "0")).update, "");
        let bytes = |state, total| pending(&manifest(state, "101").replace('}', &format!("\"BytesDownloaded\" \"25\"\n\"BytesToDownload\" \"{total}\"\n}}")));
        assert_eq!(bytes(256, 100).progress, Some(25));
        assert_eq!(bytes(256, 0).progress, None);
        assert_eq!(bytes(512, 100).progress, None);
    }
}
