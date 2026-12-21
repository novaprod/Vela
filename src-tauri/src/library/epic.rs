use super::{art::Art, Game, Launch};
use base64::Engine;
use serde_json::Value;
use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
};

fn data() -> PathBuf {
    PathBuf::from(std::env::var("ProgramData").unwrap_or_else(|_| r"C:\ProgramData".into())).join(r"Epic\EpicGamesLauncher\Data")
}

pub fn installed() -> bool {
    data().is_dir()
}

fn manifests() -> impl Iterator<Item = Value> {
    fs::read_dir(data().join("Manifests")).into_iter().flatten().flatten()
        .filter(|file| file.path().extension().is_some_and(|e| e == "item"))
        .filter_map(|file| serde_json::from_slice(&fs::read(file.path()).ok()?).ok())
}

fn status(item: &Value) -> &'static str {
    // A complete install alone says nothing about newer versions.
    if item["bIsUpdating"] == true {
        "updating"
    } else {
        match item["bIsUpdateAvailable"].as_bool().or_else(|| item["bRequiresUpdate"].as_bool()) {
            Some(true) => "waiting",
            Some(false) => "current",
            None => "",
        }
    }
}

pub fn update(app: &str) -> super::Update {
    let update = manifests().find(|item| item["AppName"] == app).as_ref().map(status).unwrap_or_default();
    super::Update { update, progress: None }
}

#[test]
fn only_reports_explicit_update_information() {
    use serde_json::json;
    assert_eq!(status(&json!({"bIsIncompleteInstall":false,"AppVersion":"1"})), "");
    assert_eq!(status(&json!({"bIsUpdateAvailable":false})), "current");
    assert_eq!(status(&json!({"bRequiresUpdate":true})), "waiting");
    assert_eq!(status(&json!({"bIsUpdating":true,"bRequiresUpdate":true})), "updating");
}

pub fn games() -> Vec<Game> {
    let catalog = catalog();
    let mut out = vec![];
    // Which catalogue items are already on this PC.
    let mut here: HashSet<String> = HashSet::new();
    for item in manifests() {
        let text = |key: &str| item[key].as_str().unwrap_or_default().to_string();
        let (app, dir, item_id) = (text("AppName"), text("InstallLocation"), text("CatalogItemId"));
        let title = clean_title(&text("DisplayName"));
        let exe = Path::new(&dir).join(text("LaunchExecutable"));
        let is_game = item["AppCategories"].as_array().is_none_or(|c| c.iter().any(|x| x == "games"));
        let is_addon = !text("MainGameAppName").is_empty() && text("MainGameAppName") != app;
        // Uninstalling a game can leave its manifest behind: check the program is there.
        if title.is_empty() || app.is_empty() || !is_game || is_addon || item["bIsIncompleteInstall"] == true || text("LaunchExecutable").is_empty() || !exe.is_file() {
            continue;
        }
        let id = format!("{}%3A{}%3A{}", text("CatalogNamespace"), text("CatalogItemId"), app);
        here.insert(item_id.clone());
        out.push(Game {
            id: format!("epic:{app}"),
            title,
            source: "epic".into(),
            dir,
            exe: exe.to_string_lossy().into_owned(),
            launch: Launch::uri(format!("com.epicgames.launcher://apps/{id}?action=launch&silent=true")),
            art: catalog.art.get(&item_id).cloned().unwrap_or_default(),
            ..Default::default()
        });
    }
    out.extend(not_installed(&catalog, &here, &out));
    out
}

/// Games the account owns that have not been put on this PC. The launcher
/// keeps its own catalogue of them on this machine, pictures included.
fn not_installed(catalog: &Catalog, here: &HashSet<String>, out: &[Game]) -> Vec<Game> {
    let mut list = vec![];
    for (item_id, (app, target, title)) in &catalog.games {
        // A manifest can outlive its uninstall, so the catalogue alone says
        // who owns a game; `here` says who already has it on disk.
        if here.contains(item_id) {
            continue;
        }
        let id = format!("epic:{app}");
        if out.iter().any(|g| g.id == id) {
            continue;
        }
        list.push(Game {
            id,
            title: title.clone(),
            source: "epic".into(),
            launch: Launch::uri(""),
            art: catalog.art.get(item_id).cloned().unwrap_or_default(),
            installed: false,
            install: target.clone(),
            ..Default::default()
        });
    }
    list
}

/// The launcher's own catalogue: picture links for every item in it, and the
/// items that are games the player owns here, ready to be listed.
#[derive(Default)]
struct Catalog {
    art: HashMap<String, Art>,
    /// Catalogue item id → the game's app, install link and title.
    games: HashMap<String, (String, String, String)>,
}

fn catalog() -> Catalog {
    let Ok(raw) = fs::read(data().join(r"Catalog\catcache.bin")) else { return Catalog::default() };
    let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(raw.trim_ascii()) else { return Catalog::default() };
    let Ok(Value::Array(items)) = serde_json::from_slice(&bytes) else { return Catalog::default() };
    read_catalog(&items)
}

fn read_catalog(items: &[Value]) -> Catalog {
    let mut out = Catalog::default();
    for item in items {
        let Some(id) = item["id"].as_str() else { continue };
        out.art.insert(id.into(), art_of(item));
        if let Some(found) = game_of(item) {
            out.games.insert(id.into(), found);
        }
    }
    out
}

/// Picture links of one catalogue item.
fn art_of(item: &Value) -> Art {
    let find = |kinds: &[&str]| {
        let images = item["keyImages"].as_array()?;
        kinds.iter().find_map(|k| images.iter().find(|i| i["type"] == *k)).and_then(|i| i["url"].as_str()).map(String::from)
    };
    Art {
        cover: find(&["DieselGameBoxTall", "OfferImageTall"]).unwrap_or_default(),
        hero: find(&["DieselGameBox", "OfferImageWide"]).unwrap_or_default(),
        logo: find(&["DieselGameBoxLogo"]).unwrap_or_default(),
        ..Default::default()
    }
}

/// Epic's catalogue sometimes loses a ™ or ® sign and leaves a `?` in its
/// place. Drop such marks unless the title really asks a question.
fn clean_title(title: &str) -> String {
    let asks = title.split(|c: char| !c.is_alphanumeric()).find(|w| !w.is_empty()).is_some_and(|w| {
        ["who", "what", "where", "when", "why", "how", "are", "is", "do", "can"].iter().any(|q| w.eq_ignore_ascii_case(q))
    });
    if asks {
        return title.to_string();
    }
    let mut out = String::with_capacity(title.len());
    let mut chars = title.chars().peekable();
    let mut prev: Option<char> = None;
    while let Some(c) = chars.next() {
        let lost_sign = c == '?' && prev.is_some_and(|p| p.is_alphanumeric()) && chars.peek().is_none_or(|&n| n == ' ');
        if !lost_sign {
            out.push(c);
        }
        prev = Some(c);
    }
    out
}

/// The item as a game the player owns, when it is one this PC can install:
/// the app id, the link that opens the launcher on the game's install page,
/// and the title. DLC and add-ons sit under other category paths than the
/// plain "games" one, which is enough to tell them apart.
fn game_of(item: &Value) -> Option<(String, String, String)> {
    let (id, title) = (item["id"].as_str()?, item["title"].as_str()?);
    if title.is_empty() || !item["categories"].as_array()?.iter().any(|c| c["path"] == "games") {
        return None;
    }
    let namespace = item["namespace"].as_str().unwrap_or_default();
    let app = item["releaseInfo"].as_array()?.iter().find_map(|release| {
        let app = release["appId"].as_str().filter(|a| !a.is_empty())?;
        release["platform"].as_array()?.iter().any(|p| p == "Windows").then(|| app.to_string())
    })?;
    let target = format!("com.epicgames.launcher://apps/{namespace}%3A{id}%3A{app}?action=install&silent=true");
    Some((app, target, clean_title(title)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_only_owned_games_windows_can_install() {
        let game = serde_json::json!({
            "id": "cid", "title": "A Game", "namespace": "ns",
            "categories": [{ "path": "games" }, { "path": "store" }],
            "releaseInfo": [{ "appId": "mac", "platform": ["Mac"] }, { "appId": "app", "platform": ["Windows", "Mac"] }],
            "keyImages": [{ "type": "DieselGameBoxTall", "url": "https://a/tall.jpg" }, { "type": "DieselGameBox", "url": "https://a/wide.jpg" }],
        });
        assert_eq!(
            game_of(&game),
            Some(("app".into(), "com.epicgames.launcher://apps/ns%3Acid%3Aapp?action=install&silent=true".into(), "A Game".into()))
        );
        // A DLC sits under a deeper path; no title or no Windows app, no listing.
        let dlc = serde_json::json!({ "id": "d", "title": "Add-on", "categories": [{ "path": "games/edition/base" }], "releaseInfo": [{ "appId": "a", "platform": ["Windows"] }] });
        let no_windows = serde_json::json!({ "id": "m", "title": "A Game", "categories": [{ "path": "games" }], "releaseInfo": [{ "appId": "a", "platform": ["Mac"] }] });
        assert_eq!(game_of(&dlc), None);
        assert_eq!(game_of(&no_windows), None);
        assert_eq!(game_of(&serde_json::json!({ "id": "x", "title": "" })), None);

        // The catalogue keeps pictures for every item, games or not.
        let catalog = read_catalog(&[game, dlc, serde_json::json!({ "id": "other", "title": "An Engine" })]);
        assert_eq!(catalog.art.len(), 3);
        assert_eq!(catalog.art["cid"].cover, "https://a/tall.jpg");
        assert_eq!(catalog.art["cid"].hero, "https://a/wide.jpg");
        assert_eq!(catalog.games.len(), 1);
        assert!(read_catalog(&[]).art.is_empty());
    }

    #[test]
    fn cleans_question_marks_left_by_lost_signs() {
        assert_eq!(clean_title("Rocket League?"), "Rocket League");
        assert_eq!(clean_title("STAR WARS? Battlefront? II: Celebration Edition"), "STAR WARS Battlefront II: Celebration Edition");
        assert_eq!(clean_title("theHunter: Call of the Wild?"), "theHunter: Call of the Wild");
        // A real question keeps its mark.
        for title in ["Who Wants to Be a Millionaire?", "What's Next?", "Where Is It?", "When? A Story", "Why Not?", "How to Win?", "Are You Ready?", "Is This It?", "Do Not Feed?", "Can You Escape?"] {
            assert_eq!(clean_title(title), title);
        }
        // Marks not right after a letter or digit, before a space or the end, stay.
        assert_eq!(clean_title("Portal 2 ?"), "Portal 2 ?");
        assert_eq!(clean_title("Game?!?"), "Game?!?");
        assert_eq!(clean_title("Doom?"), "Doom");
        assert_eq!(clean_title("A Game? Two"), "A Game Two");
    }
}
