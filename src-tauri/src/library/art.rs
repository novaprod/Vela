//! Covers, backgrounds and logos. Local files win. When a picture is missing
//! and the player allows it, it is looked up by title on the public pages of
//! Steam, GOG, Wikipedia and Bing, with no key and no account.

use super::Game;
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    fs,
    hash::{DefaultHasher, Hash, Hasher},
    io::{Cursor, Read},
    path::{Path, PathBuf},
    sync::Mutex,
    time::Duration,
};

/// Each field is a path on disk, a web address still to be downloaded, or empty.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Art {
    /// Tall box art.
    pub cover: String,
    /// Wide background.
    pub hero: String,
    /// Title with a transparent background.
    pub logo: String,
    /// Small banner with the title on it.
    pub wide: String,
    pub icon: String,
}

impl Art {
    fn fields(&mut self) -> [&mut String; 5] {
        [&mut self.cover, &mut self.hero, &mut self.logo, &mut self.wide, &mut self.icon]
    }
}

const CDN: &str = "https://shared.steamstatic.com/store_item_assets/steam/apps";

pub fn name_for(key: &str) -> String {
    let mut h = DefaultHasher::new();
    key.hash(&mut h);
    format!("{:016x}", h.finish())
}

/// Fills in whatever is missing. Returns true when something changed.
pub fn complete(game: &mut Game, cache: &Path, online: bool) -> bool {
    let before = (game.art.clone(), game.color.clone());
    if game.app {
        // An app shows its own icon on its colour, never a picture found online.
        drop_web(&mut game.art);
        game.color = main_color(Path::new(&game.art.icon)).unwrap_or_default();
    }
    for field in game.art.fields() {
        if field.starts_with("https://") {
            *field = if online { download(field, cache).unwrap_or_default() } else { String::new() };
        } else if !field.is_empty() && !Path::new(field).is_file() {
            field.clear();
        }
    }
    if online && !game.app && !game.launch.app().starts_with("web:") {
        fill_missing(game, cache);
    }
    if game.art.cover.is_empty() && game.art.icon.is_empty() && !game.exe.is_empty() {
        let file = cache.join(format!("{}.png", name_for(&game.exe)));
        if file.is_file() || crate::apps::save_icon(&game.exe, &file) {
            game.art.icon = file.to_string_lossy().into_owned();
        }
    }
    if game.color.is_empty() {
        let a = &game.art;
        game.color = [&a.hero, &a.cover, &a.wide, &a.icon].iter().find(|p| !p.is_empty()).and_then(|p| main_color(Path::new(p))).unwrap_or_default();
    }
    before != (game.art.clone(), game.color.clone())
}

/// Drops pictures found on the web (files named `web-*` in the art folder).
/// Covers chosen by the player are kept elsewhere, so they are never touched.
pub fn drop_web(art: &mut Art) -> bool {
    let mut changed = false;
    for field in art.fields() {
        if Path::new(field.as_str()).file_name().is_some_and(|n| n.to_string_lossy().starts_with("web-")) {
            field.clear();
            changed = true;
        }
    }
    changed
}

#[derive(Default, Deserialize, Serialize)]
struct Miss {
    cover: u64,
    hero: u64,
}

fn retry(last: u64, now: u64) -> bool {
    last == 0 || last > now || now - last >= 3 * 86400
}

fn remember(file: &Path, title: &str, cover: bool, hero: bool) {
    if !cover && !hero {
        return;
    }
    // Scan workers share this file. Keep the network outside the lock.
    static WRITER: Mutex<()> = Mutex::new(());
    let _guard = WRITER.lock().unwrap();
    let mut list = crate::store::read_json::<HashMap<String, Miss>>(file).unwrap_or_default();
    let now = crate::store::now();
    list.retain(|_, m| !retry(m.cover, now) || !retry(m.hero, now));
    let miss = list.entry(title.to_string()).or_default();
    if cover {
        miss.cover = now;
    }
    if hero {
        miss.hero = now;
    }
    let _ = crate::store::write_json(file, &list);
}

fn fill_missing(game: &mut Game, cache: &Path) {
    let art = &mut game.art;
    let title = &game.title;
    let file = cache.join("missed.json");
    let mut cover = art.cover.is_empty();
    let mut hero = art.hero.is_empty();
    if cover || hero {
        if let Some(miss) = crate::store::read_json::<HashMap<String, Miss>>(&file).and_then(|mut list| list.remove(title)) {
            let now = crate::store::now();
            cover &= retry(miss.cover, now);
            hero &= retry(miss.hero, now);
        }
    }
    let place = if let Some(id) = game.id.strip_prefix("steam:") {
        Some(Place::Steam(id.into()))
    } else if !cover && !hero {
        return;
    } else if let Some(id) = game.id.strip_prefix("gog:") {
        Some(Place::Gog(id.into()))
    } else if matches!(game.source.as_str(), "roblox" | "minecraft") {
        None
    } else {
        find(title)
    };
    match place {
        Some(Place::Steam(id)) => from_steam(art, &id, cache, cover, hero),
        Some(Place::Gog(id)) => from_gog(art, &id, cache, cover, hero),
        None => {}
    }
    if cover && art.cover.is_empty() {
        art.cover = wikipedia(title, cache).or_else(|| bing(title, cache, Shape::Cover)).unwrap_or_default();
    }
    if hero && art.hero.is_empty() {
        art.hero = bing(title, cache, Shape::Hero).unwrap_or_default();
    }
    remember(&file, title, cover && art.cover.is_empty(), hero && art.hero.is_empty());
}

fn from_steam(art: &mut Art, id: &str, cache: &Path, cover: bool, hero: bool) {
    for (field, file, wanted) in [
        (&mut art.cover, "library_600x900.jpg", cover),
        (&mut art.hero, "library_hero.jpg", hero),
        (&mut art.logo, "logo.png", true),
        (&mut art.wide, "header.jpg", true),
    ] {
        if wanted && field.is_empty() {
            *field = download(&format!("{CDN}/{id}/{file}"), cache).unwrap_or_default();
        }
    }
    // The usual address was empty: ask Steam where the pictures are now.
    if (cover && art.cover.is_empty()) || (hero && art.hero.is_empty()) {
        let Some(urls) = steam_assets(&[id.to_string()]).remove(id) else { return };
        for (field, url, wanted) in [(&mut art.cover, urls.cover, cover), (&mut art.hero, urls.hero, hero), (&mut art.wide, urls.wide, true)] {
            if wanted && field.is_empty() && !url.is_empty() {
                *field = download(&url, cache).unwrap_or_default();
            }
        }
    }
}

fn from_gog(art: &mut Art, id: &str, cache: &Path, cover: bool, hero: bool) {
    let Some(data) = get_json(&format!("https://api.gog.com/v2/games/{id}")) else { return };
    let link = |key: &str| {
        let url = data["_links"][key]["href"].as_str()?.replace("{formatter}", "glx_vertical_cover").replace("{ext}", "jpg");
        download(&url, cache)
    };
    if cover {
        art.cover = link("boxArtImage").unwrap_or_default();
    }
    if hero {
        art.hero = link("galaxyBackgroundImage").unwrap_or_default();
    }
}

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new().timeout_connect(Duration::from_secs(5)).timeout(Duration::from_secs(20)).https_only(true).user_agent("Vela").build()
}

pub(crate) fn get_json(url: &str) -> Option<serde_json::Value> {
    agent().get(url).call().ok()?.into_json().ok()
}

/// One game's card in Steam's public catalogue, with votes and clips.
pub(crate) fn store_item(app: u64, language: &str) -> Option<serde_json::Value> {
    let country = if language == "italian" { "IT" } else { "US" };
    let input = serde_json::json!({ "ids": [{ "appid": app }], "context": { "language": language, "country_code": country }, "data_request": { "include_reviews": true, "include_trailers": true } });
    let ask = agent().get("https://api.steampowered.com/IStoreBrowseService/GetItems/v1/").query("input_json", &input.to_string());
    let mut data: serde_json::Value = ask.call().ok()?.into_json().ok()?;
    Some(data["response"]["store_items"][0].take())
}

/// A small file, whole or not at all.
pub(crate) fn get_bytes(url: &str) -> Option<Vec<u8>> {
    const LIMIT: u64 = 12 * 1024 * 1024;
    let mut bytes = vec![];
    agent().get(url).call().ok()?.into_reader().take(LIMIT + 1).read_to_end(&mut bytes).ok()?;
    (bytes.len() as u64 <= LIMIT).then_some(bytes)
}

// ---- titles ---------------------------------------------------------------------

/// A title as words that can be compared: no signs, no accents, and roman
/// numbers written like the others, so "VI" equals "6".
fn words(title: &str) -> Vec<String> {
    let fold = |c: char| match c {
        'à' | 'á' | 'â' | 'ä' | 'ã' | 'å' => 'a',
        'è' | 'é' | 'ê' | 'ë' => 'e',
        'ì' | 'í' | 'î' | 'ï' => 'i',
        'ò' | 'ó' | 'ô' | 'ö' | 'õ' => 'o',
        'ù' | 'ú' | 'û' | 'ü' => 'u',
        'ç' => 'c',
        'ñ' => 'n',
        c => c,
    };
    let text: String = title.to_lowercase().replace('&', " and ").replace(['\'', '’', '™', '®', '©'], "").chars().map(fold).collect();
    text.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(number).collect()
}

/// "I" and "X" stay letters: too many titles use them as a name.
fn number(word: &str) -> String {
    const ROMAN: [(&str, &str); 14] = [
        ("ii", "2"), ("iii", "3"), ("iv", "4"), ("v", "5"), ("vi", "6"), ("vii", "7"), ("viii", "8"), ("ix", "9"),
        ("xi", "11"), ("xii", "12"), ("xiii", "13"), ("xiv", "14"), ("xv", "15"), ("xvi", "16"),
    ];
    ROMAN.iter().find(|(r, _)| *r == word).map(|(_, n)| *n).unwrap_or(word).to_string()
}

/// The title without what stores add to it: editions, notes in brackets, launcher words.
fn short(title: &str) -> Vec<String> {
    const EXTRA: [&str; 16] = [
        "edition", "deluxe", "ultimate", "gold", "goty", "complete", "definitive", "standard", "premium", "digital", "legacy", "enhanced",
        "launcher", "steam", "pc", "windows",
    ];
    const YEAR: [&str; 4] = ["game", "of", "the", "year"];
    let mut depth = 0;
    let mut bare = String::new();
    for c in title.chars() {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth -= 1,
            _ if depth <= 0 => bare.push(c),
            _ => {}
        }
    }
    let mut list = words(&bare);
    while list.len() > 1 {
        let end = list.len();
        let year = |to: usize| to > 4 && list[to - 4..to].iter().zip(YEAR).all(|(a, b)| a == b);
        let last = list[end - 1].as_str();
        let cut = if year(end) {
            4
        } else if last == "edition" && year(end - 1) {
            5
        } else if last == "edition" && end > 2 && !list[end - 2].chars().all(|c| c.is_ascii_digit()) {
            2 // "Special Edition", "Anniversary Edition": the word before belongs to it.
        } else if EXTRA.contains(&last) {
            1
        } else {
            break;
        };
        list.truncate(end - cut);
    }
    list
}

/// From here up two titles are the same game. A wrong cover is worse than none.
const SURE: u32 = 80;

/// How much a name found in a store looks like the title, from 0 to 100.
fn score(title: &str, name: &str) -> u32 {
    let (a, b) = (words(title), words(name));
    let (full, other) = (a.concat(), b.concat());
    if full.len() < 2 {
        return 0;
    }
    if full == other {
        return 100;
    }
    if short(title).concat() == short(name).concat() {
        return 90;
    }
    // A slightly longer official title, such as "Siege" renamed to "Siege X"; never a sequel.
    let sequel = |rest: &str| rest.chars().any(|c| c.is_ascii_digit());
    if full.len() >= 8 && other.len() <= full.len() + 2 && other.strip_prefix(&full).is_some_and(|rest| !sequel(rest)) {
        return SURE;
    }
    let same = a.iter().filter(|w| b.contains(w)).count();
    ((same * 140 / (a.len() + b.len())) as u32).min(SURE - 1)
}

fn best_match(title: &str, results: &[(String, String)]) -> Option<String> {
    let mut best: Option<(u32, &String)> = None;
    for (id, name) in results {
        let s = score(title, name);
        // At the same score the store's own order decides.
        if s >= SURE && best.map_or(true, |(top, _)| s > top) {
            best = Some((s, id));
        }
    }
    best.map(|(_, id)| id.clone())
}

/// What to type in a store's search box: the title, then its shorter form.
fn terms(title: &str) -> Vec<String> {
    let clean: String = title.chars().map(|c| if c.is_alphanumeric() || " -'.:&".contains(c) { c } else { ' ' }).collect();
    let mut list = vec![clean.split_whitespace().collect::<Vec<_>>().join(" ")];
    let brief = short(title);
    if brief.len() < words(title).len() {
        list.push(brief.join(" "));
    }
    list.retain(|t| t.chars().count() > 1);
    list
}

// ---- the two stores ---------------------------------------------------------------

fn items(ask: ureq::Request, list: &str) -> Vec<serde_json::Value> {
    let data: serde_json::Value = ask.call().ok().and_then(|r| r.into_json().ok()).unwrap_or_default();
    data[list].as_array().cloned().unwrap_or_default()
}

/// Id and name.
fn search_steam(term: &str) -> Vec<(String, String)> {
    let ask = agent().get("https://store.steampowered.com/api/storesearch/").query("term", term).query("l", "english").query("cc", "US");
    items(ask, "items").iter().filter_map(|i| Some((i["id"].as_u64()?.to_string(), i["name"].as_str()?.to_string()))).collect()
}

/// Id, name and cover address.
fn search_gog(term: &str) -> Vec<(String, String, String)> {
    let ask = agent()
        .get("https://catalog.gog.com/v1/catalog")
        .query("limit", "24")
        .query("query", &format!("like:{term}"))
        .query("productType", "in:game,pack")
        .query("countryCode", "US")
        .query("currencyCode", "USD")
        .query("locale", "en-US");
    items(ask, "products")
        .iter()
        .filter_map(|i| Some((i["id"].as_str()?.to_string(), i["title"].as_str()?.to_string(), i["coverVertical"].as_str().unwrap_or_default().to_string())))
        .collect()
}

/// Where Steam keeps the pictures of these games today. Newer games have them
/// at addresses that cannot be guessed from the id.
fn steam_assets(ids: &[String]) -> HashMap<String, Art> {
    let list: Vec<serde_json::Value> = ids.iter().filter_map(|id| id.parse::<u32>().ok()).map(|id| serde_json::json!({ "appid": id })).collect();
    if list.is_empty() {
        return HashMap::new();
    }
    let input = serde_json::json!({ "ids": list, "context": { "language": "english", "country_code": "US" }, "data_request": { "include_assets": true } });
    let ask = agent().get("https://api.steampowered.com/IStoreBrowseService/GetItems/v1/").query("input_json", &input.to_string());
    let data: serde_json::Value = ask.call().ok().and_then(|r| r.into_json().ok()).unwrap_or_default();
    read_assets(&data)
}

fn read_assets(data: &serde_json::Value) -> HashMap<String, Art> {
    let mut out = HashMap::new();
    for item in data["response"]["store_items"].as_array().into_iter().flatten() {
        let Some(id) = item["appid"].as_u64() else { continue };
        let assets = &item["assets"];
        let form = assets["asset_url_format"].as_str().unwrap_or_default().split('?').next().unwrap_or_default();
        if !form.contains("${FILENAME}") {
            continue;
        }
        let link = |names: &[&str]| {
            let file = names.iter().find_map(|n| assets[*n].as_str()).filter(|f| !f.is_empty());
            file.map(|f| format!("https://shared.steamstatic.com/store_item_assets/{}", form.replace("${FILENAME}", f))).unwrap_or_default()
        };
        let art = Art { cover: link(&["library_capsule_2x", "library_capsule"]), hero: link(&["library_hero"]), wide: link(&["header"]), ..Default::default() };
        out.insert(id.to_string(), art);
    }
    out
}

/// Names of games by their Steam ids, from the same public list the covers
/// come from. Without internet nothing comes back, and the games simply stay
/// unlisted until the next scan.
pub(crate) fn steam_names(ids: &[String]) -> HashMap<String, String> {
    let list: Vec<serde_json::Value> = ids.iter().filter_map(|id| id.parse::<u32>().ok()).map(|id| serde_json::json!({ "appid": id })).collect();
    if list.is_empty() {
        return HashMap::new();
    }
    let input = serde_json::json!({ "ids": list, "context": { "language": "english", "country_code": "US" }, "data_request": {} });
    let ask = agent().get("https://api.steampowered.com/IStoreBrowseService/GetItems/v1/").query("input_json", &input.to_string());
    let data: serde_json::Value = ask.call().ok().and_then(|r| r.into_json().ok()).unwrap_or_default();
    read_names(&data)
}

/// Keeps the names of real games only: the store itself says a game is listed
/// and visible, a DLC names the game it belongs to instead of itself, and
/// videos and tools (type 6, and Lepton) are not games.
fn read_names(data: &serde_json::Value) -> HashMap<String, String> {
    let mut out = HashMap::new();
    for item in data["response"]["store_items"].as_array().into_iter().flatten() {
        let (Some(id), Some(name)) = (item["appid"].as_u64(), item["name"].as_str()) else { continue };
        let part_of_another = item["related_items"]["parent_appid"].as_u64().unwrap_or(0) != 0;
        let software = item["type"].as_u64() == Some(6);
        if item["success"] != 1 || !item["visible"].as_bool().unwrap_or(false) || name.is_empty() || part_of_another || software || name == "Lepton" {
            continue;
        }
        out.insert(id.to_string(), name.to_string());
    }
    out
}

pub(crate) enum Place {
    Steam(String),
    Gog(String),
}

/// The same game in one of the stores, only when it is certain.
pub(crate) fn find(title: &str) -> Option<Place> {
    let terms = terms(title);
    let steam = terms.iter().find_map(|t| best_match(title, &search_steam(t))).map(Place::Steam);
    steam.or_else(|| {
        terms.iter().find_map(|t| {
            let list: Vec<_> = search_gog(t).into_iter().map(|(id, name, _)| (id, name)).collect();
            best_match(title, &list).map(Place::Gog)
        })
    })
}

// ---- pictures outside the stores --------------------------------------------------

fn wiki_covers<'a>(title: &str, data: &'a serde_json::Value) -> Vec<&'a str> {
    let Some(pages) = data["query"]["pages"].as_object() else { return vec![] };
    let mut covers: Vec<_> = pages.values().filter_map(|p| {
        let name = p["title"].as_str()?;
        // score already ignores notes in brackets, including the game's year.
        if score(title, name) < SURE || !p["description"].as_str()?.to_lowercase().contains("video game") {
            return None;
        }
        let image = &p["original"];
        if image["width"].as_u64()? >= image["height"].as_u64()? {
            return None;
        }
        Some((p["index"].as_u64().unwrap_or(u64::MAX), image["source"].as_str()?))
    }).collect();
    covers.sort_by_key(|(index, _)| *index);
    covers.into_iter().map(|(_, url)| url).collect()
}

fn wikipedia(title: &str, cache: &Path) -> Option<String> {
    let data = agent().get("https://en.wikipedia.org/w/api.php")
        .query("action", "query").query("generator", "search")
        .query("gsrsearch", &format!("{title} video game")).query("gsrlimit", "5")
        .query("prop", "pageimages|description").query("piprop", "original").query("format", "json")
        .call().ok()?.into_json().ok()?;
    wiki_covers(title, &data).into_iter().find_map(|url| web_picture(url, cache, Shape::Portrait))
}

#[derive(Clone, Copy)]
enum Shape {
    Portrait,
    Cover,
    Hero,
}

fn fits(shape: Shape, width: u32, height: u32) -> bool {
    let (w, h) = (u64::from(width), u64::from(height));
    match shape {
        Shape::Portrait => w > 0 && w < h,
        Shape::Cover => w >= 300 && h >= 450 && (60 * h..=78 * h).contains(&(100 * w)),
        Shape::Hero => w >= 1280 && (16 * h..=19 * h).contains(&(10 * w)),
    }
}

fn bing_urls(title: &str, html: &str, cover: bool) -> Vec<String> {
    let needed = words(title);
    // One word is too vague for a picture search: it would find anything.
    if needed.len() < 2 {
        return vec![];
    }
    // The tile's m attribute is HTML-escaped JSON. Count rejected tiles too.
    html.match_indices("m=")
        .filter(|(i, _)| *i > 0 && html.as_bytes()[i - 1].is_ascii_whitespace())
        .take(8)
        .filter_map(|(i, _)| {
            let value = html[i + 2..].trim_start();
            let quote = value.chars().next().filter(|&c| matches!(c, '"' | '\''))?;
            let (raw, _) = value[1..].split_once(quote)?;
            let json = raw.replace("&quot;", "\"").replace("&#34;", "\"").replace("&#39;", "'")
                .replace("&apos;", "'").replace("&lt;", "<").replace("&gt;", ">").replace("&amp;", "&");
            let tile: serde_json::Value = serde_json::from_str(&json).ok()?;
            let page = words(tile["t"].as_str()?);
            let url = tile["murl"].as_str()?;
            let named = needed.iter().all(|w| page.contains(w));
            let kind = !cover || cover_title(&page);
            (url.starts_with("https://") && named && kind).then(|| url.to_string())
        }).collect()
}

/// A cover's picture title must say it is a cover or about games.
fn cover_title(page: &[String]) -> bool {
    const WORDS: [&str; 7] = ["game", "cover", "steam", "playstation", "xbox", "switch", "pc"];
    WORDS.iter().any(|w| page.iter().any(|p| p == w)) || page.windows(2).any(|w| w[0] == "box" && w[1] == "art")
}

fn bing(title: &str, cache: &Path, shape: Shape) -> Option<String> {
    // A one-word title has nothing to tell Bing apart from any other picture.
    if words(title).len() < 2 {
        return None;
    }
    let (aspect, query) = match shape {
        Shape::Hero => ("wide", "game wallpaper"),
        _ => ("tall", "game cover art"),
    };
    let url = format!("https://www.bing.com/images/search?qft=+filterui:aspect-{aspect}+filterui:imagesize-large&form=IRFLTR");
    let html = agent().get(&url)
        .query("q", &format!("{title} {query}"))
        .call().ok()?.into_string().ok()?;
    bing_urls(title, &html, matches!(shape, Shape::Cover)).iter().find_map(|url| web_picture(url, cache, shape))
}

fn web_picture(url: &str, cache: &Path, shape: Shape) -> Option<String> {
    let (bytes, _) = fetch(url)?;
    let file = save_picture(&bytes, &cache.join(format!("web-{}", name_for(url))), shape)?;
    #[cfg(test)]
    println!("{url}");
    Some(file)
}

fn save_picture(bytes: &[u8], base: &Path, shape: Shape) -> Option<String> {
    // Check dimensions before allocating pixels for an unknown site.
    let (w, h) = image::ImageReader::new(Cursor::new(bytes)).with_guessed_format().ok()?.into_dimensions().ok()?;
    if !fits(shape, w, h) || u64::from(w) * u64::from(h) > 32_000_000 {
        return None;
    }
    let mut picture = image::load_from_memory(bytes).ok()?;
    if h > 900 {
        picture = picture.resize(w, 900, image::imageops::FilterType::Triangle);
    }
    fs::create_dir_all(base.parent()?).ok()?;
    let file = base.with_extension("jpg");
    picture.to_rgb8().save(&file).ok()?;
    Some(file.to_string_lossy().into_owned())
}

/// A cover the player can choose.
pub struct Found {
    pub title: String,
    pub url: String,
}

/// Covers for a title typed by the player, the most alike first.
pub fn search(title: &str) -> Vec<Found> {
    let terms = terms(title);
    let aside = |name: &str| words(name).iter().any(|w| matches!(w.as_str(), "soundtrack" | "ost" | "demo" | "artbook" | "wallpaper" | "wallpapers"));
    let mut steam: Vec<(String, String)> = vec![];
    for (id, name) in terms.iter().flat_map(|t| search_steam(t)) {
        if (!aside(&name) || aside(title)) && !steam.iter().any(|(known, _)| *known == id) {
            steam.push((id, name));
        }
    }
    let assets = steam_assets(&steam.iter().map(|(id, _)| id.clone()).collect::<Vec<_>>());
    let mut list: Vec<(u32, Found)> = vec![];
    for (id, name) in steam {
        if let Some(art) = assets.get(&id).filter(|a| !a.cover.is_empty()) {
            list.push((score(title, &name), Found { title: name, url: art.cover.clone() }));
        }
    }
    // GOG answers with anything vaguely close: keep what shares enough words.
    for (_, name, url) in terms.iter().flat_map(|t| search_gog(t)) {
        let s = score(title, &name);
        if s >= 35 && url.starts_with("https://") && !list.iter().any(|(_, f)| f.url == url) {
            list.push((s, Found { title: name, url }));
        }
    }
    list.sort_by_key(|(s, _)| std::cmp::Reverse(*s));
    list.into_iter().take(24).map(|(_, f)| f).collect()
}

/// Copies a picture of the player next to the others, not larger than needed.
pub fn keep(file: &Path, cache: &Path, id: &str) -> Option<String> {
    let mut picture = image::ImageReader::open(file).ok()?.with_guessed_format().ok()?.decode().ok()?;
    if picture.width().max(picture.height()) > 1200 {
        picture = picture.resize(1200, 1200, image::imageops::FilterType::Triangle);
    }
    fs::create_dir_all(cache).ok()?;
    let base = cache.join(format!("own-{}-{}", name_for(id), crate::store::now()));
    let file = if picture.color().has_alpha() {
        let file = base.with_extension("png");
        picture.to_rgba8().save(&file).ok()?;
        file
    } else {
        let file = base.with_extension("jpg");
        picture.to_rgb8().save(&file).ok()?;
        file
    };
    Some(file.to_string_lossy().into_owned())
}

pub fn download(url: &str, cache: &Path) -> Option<String> {
    if let Some(path) = cached(url, cache) {
        return Some(path);
    }
    let (bytes, ext) = fetch(url)?;
    let file = cache.join(name_for(url)).with_extension(ext);
    fs::create_dir_all(cache).ok()?;
    fs::write(&file, bytes).ok()?;
    Some(file.to_string_lossy().into_owned())
}

pub(crate) fn cached(url: &str, cache: &Path) -> Option<String> {
    let base = cache.join(name_for(url));
    for ext in ["jpg", "png", "webp"] {
        let file = base.with_extension(ext);
        if file.is_file() {
            return Some(file.to_string_lossy().into_owned());
        }
    }
    None
}

fn fetch(url: &str) -> Option<(Vec<u8>, &'static str)> {
    const LIMIT: u64 = 12 * 1024 * 1024;
    let mut bytes = vec![];
    agent().get(url).call().ok()?.into_reader().take(LIMIT).read_to_end(&mut bytes).ok()?;
    // Trust the content, not the address: anything that is not a picture is dropped.
    let ext = match image::guess_format(&bytes).ok()? {
        image::ImageFormat::Jpeg => "jpg",
        image::ImageFormat::Png => "png",
        image::ImageFormat::WebP => "webp",
        _ => return None,
    };
    Some((bytes, ext))
}

/// The most telling colour of a picture, as "r g b". Strong colours count more
/// than greys, and the result is kept bright enough to light up the interface.
pub fn main_color(path: &Path) -> Option<String> {
    let small = image::open(path).ok()?.thumbnail(48, 48).to_rgba8();
    let mut bins = [[0f32; 4]; 24];
    for p in small.pixels().filter(|p| p[3] > 128) {
        let (h, s, v) = hsv(p[0], p[1], p[2]);
        let weight = s * s * v;
        let bin = &mut bins[((h / 15.0) as usize).min(23)];
        bin[0] += weight;
        for i in 0..3 {
            bin[i + 1] += p[i] as f32 * weight;
        }
    }
    let best = bins.iter().max_by(|a, b| a[0].total_cmp(&b[0]))?;
    if best[0] < 4.0 {
        return None; // Black and white art: let the theme decide.
    }
    let rgb = [best[1] / best[0], best[2] / best[0], best[3] / best[0]];
    let top = rgb.iter().copied().fold(1.0, f32::max);
    let lift = (215.0 / top).max(1.0);
    let c = rgb.map(|x| (x * lift).min(255.0) as u8);
    Some(format!("{} {} {}", c[0], c[1], c[2]))
}

fn hsv(r: u8, g: u8, b: u8) -> (f32, f32, f32) {
    let (r, g, b) = (r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let d = max - min;
    let h = if d == 0.0 {
        0.0
    } else if max == r {
        60.0 * ((g - b) / d).rem_euclid(6.0)
    } else if max == g {
        60.0 * ((b - r) / d + 2.0)
    } else {
        60.0 * ((r - g) / d + 4.0)
    };
    (h, if max == 0.0 { 0.0 } else { d / max }, max)
}

pub fn cache_dir(data: &Path) -> PathBuf {
    data.join("art")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn results(names: &[&str]) -> Vec<(String, String)> {
        names.iter().enumerate().map(|(i, n)| (i.to_string(), n.to_string())).collect()
    }

    #[test]
    fn matches_titles_carefully() {
        assert_eq!(best_match("Tom Clancy's Rainbow Six Siege", &results(&["Other", "Tom Clancy’s Rainbow Six® Siege X"])).as_deref(), Some("1"));
        assert_eq!(best_match("Steep", &results(&["Steep™"])).as_deref(), Some("0"));
        // A sequel or a demo is not the same game.
        assert_eq!(best_match("Portal", &results(&["Portal 2"])), None);
        assert_eq!(best_match("Delta Force", &results(&["Delta Force: Black Hawk Down"])), None);
    }

    #[test]
    fn the_same_game_under_another_name() {
        for (title, name) in [
            ("Final Fantasy VII", "Final Fantasy 7"),
            ("Grand Theft Auto V", "Grand Theft Auto V Legacy"),
            ("The Witcher 3: Wild Hunt - Game of the Year Edition", "The Witcher® 3: Wild Hunt"),
            ("Batman: Arkham City Game of the Year", "Batman Arkham City"),
            ("The Elder Scrolls V: Skyrim Special Edition", "The Elder Scrolls V: Skyrim"),
            ("Ori & the Blind Forest: Definitive Edition", "Ori and the Blind Forest"),
            ("Alan Wake (2012)", "Alan Wake"),
            ("Assassin's Creed II", "Assassin’s Creed 2"),
            ("Pokémon Trading", "Pokemon Trading"),
            ("DARK SOULS™ III Digital Deluxe Edition", "Dark Souls III"),
            ("Fallout 4 GOTY", "Fallout 4"),
        ] {
            assert!(score(title, name) >= SURE, "{title} = {name}: {}", score(title, name));
        }
    }

    #[test]
    fn a_different_game_is_never_taken() {
        for (title, name) in [
            ("Portal", "Portal 2"),
            ("Dark Souls II", "Dark Souls III"),
            ("Final Fantasy VII", "Final Fantasy VIII"),
            ("Rainbow Six Siege", "Rainbow Six Siege 2"),
            ("FIFA 22", "FIFA 23"),
            ("Doom", "Doom Eternal"),
            ("Delta Force", "Delta Force: Black Hawk Down"),
            ("Hades", "Hades Original Soundtrack"),
            ("Mega Man X", "Mega Man 10"),
            ("Cyberpunk 2077", "Cyberpunk"),
            ("It Takes Two", "It Takes a War"),
            ("The The Game", "The Game"),
            ("", "Anything"),
        ] {
            assert!(score(title, name) < SURE, "{title} is not {name}: {}", score(title, name));
        }
    }

    #[test]
    fn searches_again_with_the_shorter_title() {
        assert_eq!(terms("Alan Wake® (2012)"), ["Alan Wake 2012", "alan wake"]);
        assert_eq!(terms("Steep"), ["Steep"]);
        assert!(terms("®").is_empty());
    }

    #[test]
    fn reads_where_steam_keeps_the_pictures() {
        let data = serde_json::json!({ "response": { "store_items": [
            { "appid": 10, "assets": { "asset_url_format": "steam/apps/10/${FILENAME}?t=5", "library_capsule": "ab/library_capsule.jpg", "header": "header.jpg" } },
            { "appid": 11 },
        ] } });
        let found = read_assets(&data);
        assert_eq!(found.len(), 1);
        assert_eq!(found["10"].cover, "https://shared.steamstatic.com/store_item_assets/steam/apps/10/ab/library_capsule.jpg");
        assert_eq!(found["10"].hero, "");
    }

    #[test]
    fn reads_only_the_names_of_real_games() {
        let data = serde_json::json!({ "response": { "store_items": [
            { "appid": 10, "success": 1, "visible": true, "name": "A Game", "type": 0 },
            { "appid": 20, "success": 15, "visible": false, "name": "", "type": 0 },
            { "appid": 30, "success": 1, "visible": true, "name": "Some DLC", "type": 4, "related_items": { "parent_appid": 10 } },
            { "appid": 40, "success": 1, "visible": false, "name": "Not Public", "type": 0 },
            { "appid": 50, "success": 1, "visible": true, "type": 0 },
            { "appid": 60, "success": 1, "visible": true, "name": "Source Filmmaker", "type": 6 },
            { "appid": 70, "success": 1, "visible": true, "name": "Steam 360 Video Player", "type": 6 },
            { "appid": 80, "success": 1, "visible": true, "name": "Are you ready for Valve Index?", "type": 6 },
            { "appid": 90, "success": 1, "visible": true, "name": "Lepton", "type": 0 },
            { "appid": 100, "success": 1, "visible": true, "name": "SteamVR Benchmark", "type": 14 },
            { "appid": 110, "success": 1, "visible": true, "name": "Wallpaper Thing", "type": 14 },
            { "name": "No id" },
        ] } });
        let names = read_names(&data);
        assert_eq!(names.len(), 3);
        assert_eq!(names["10"], "A Game");
        assert_eq!(names["100"], "SteamVR Benchmark");
        assert_eq!(names["110"], "Wallpaper Thing");
        assert!(read_names(&serde_json::Value::Null).is_empty());
    }

    #[test]
    fn wikipedia_keeps_portrait_game_art_in_search_order() {
        let page = |name, description, index, width| serde_json::json!({
            "title": name, "description": description, "index": index,
            "original": { "source": format!("https://example.org/{index}"), "width": width, "height": 400 }
        });
        let data = serde_json::json!({"query":{"pages":{
            "1": page("Blue Sea (2013 video game)", "Adventure video game", 5, 270),
            "2": page("Blue Sea II", "Video game", 1, 270),
            "3": page("Blue Sea", "2013 film", 2, 270),
            "4": page("Blue Sea", "Video game", 3, 500),
            "5": page("Blue Sea (video game)", "Video game", 4, 240)
        }}});
        assert_eq!(wiki_covers("Blue Sea", &data), ["https://example.org/4", "https://example.org/5"]);
        assert!(wiki_covers("Blue Sea", &serde_json::Value::Null).is_empty());
    }

    #[test]
    fn bing_reads_only_eight_tiles_and_checks_whole_words() {
        let html = r#"<a class="iusc" m="{&quot;t&quot;:&quot;Blue Sea II cover&quot;,&quot;murl&quot;:&quot;https://a/b?c=1&amp;d=2&quot;}">
            <a m='{"t":"Blue Seaside 2","murl":"https://b"}'>
            <a m='{"t":"Sea II","murl":"https://c"}'>
            <a m='{"t":"Wallpaper | Blue Sea 2","murl":"https:\/\/d"}'>
            <a m='bad'><a m='{}'><a m='{}'><a m='{}'>
            <a m='{"t":"Blue Sea II","murl":"https://ninth"}'>"#;
        // A cover needs a cover word too; a wallpaper may pass for a hero.
        assert_eq!(bing_urls("Blue Sea 2", html, true), ["https://a/b?c=1&d=2"]);
        assert_eq!(bing_urls("Blue Sea 2", html, false), ["https://a/b?c=1&d=2", "https://d"]);
        assert!(bing_urls("", html, true).is_empty());
    }

    #[test]
    fn bing_needs_two_words_and_a_cover_word_for_covers() {
        let html = r#"
            <a m='{"t":"Blue Sea 2 cover","murl":"https://cover"}'>
            <a m='{"t":"Blue Sea 2 box art","murl":"https://boxart"}'>
            <a m='{"t":"Blue Sea 2 game","murl":"https://game"}'>
            <a m='{"t":"Blue Sea 2 wallpaper","murl":"https://hero"}'>
            <a m='{"t":"Blue Sea 2 review","murl":"https://review"}'>
            <a m='{"t":"Blue Sea 3 steam","murl":"https://sequel"}'>
            <a m='{"t":"Blue cover","murl":"https://one"}'>"#;
        assert_eq!(bing_urls("Blue Sea 2", html, true), ["https://cover", "https://boxart", "https://game"]);
        assert_eq!(bing_urls("Blue Sea 2", html, false), ["https://cover", "https://boxart", "https://game", "https://hero", "https://review"]);
        // One word, even in a tile title, never uses Bing.
        assert!(bing_urls("Blue", html, true).is_empty());
        assert!(bing_urls("Blue", html, false).is_empty());
    }

    #[test]
    fn drops_only_web_pictures() {
        let mut art = Art {
            cover: r"C:\Data\art\web-abc.jpg".into(),
            hero: r"C:\Data\art\own-1.jpg".into(),
            logo: r"C:\Data\art\9f8e.jpg".into(),
            ..Default::default()
        };
        assert!(drop_web(&mut art));
        assert_eq!(art.cover, "");
        assert_eq!(art.hero, r"C:\Data\art\own-1.jpg");
        assert_eq!(art.logo, r"C:\Data\art\9f8e.jpg");
        assert!(!drop_web(&mut art));
    }

    #[test]
    fn apps_drop_web_pictures_and_skip_online_search() {
        let dir = std::env::temp_dir().join(format!("vela-app-art-{}", std::process::id()));
        let art_dir = dir.join("art");
        fs::create_dir_all(&art_dir).unwrap();
        let web = art_dir.join("web-test.jpg");
        let icon = dir.join("icon.png");
        image::RgbImage::from_fn(32, 32, |_, _| image::Rgb([20, 120, 220])).save(&icon).unwrap();
        fs::write(&web, b"x").unwrap();
        let mut game = Game {
            title: "Chat GPT".into(),
            app: true,
            art: Art {
                cover: web.to_string_lossy().into_owned(),
                hero: "https://example.org/wrong.jpg".into(),
                icon: icon.to_string_lossy().into_owned(),
                ..Default::default()
            },
            ..Default::default()
        };
        // The web picture goes, the app's own icon stays and colours it.
        assert!(complete(&mut game, &art_dir, false));
        assert!(game.art.cover.is_empty() && game.art.hero.is_empty());
        assert_eq!(game.art.icon, icon.to_string_lossy());
        assert!(!game.color.is_empty());
        // An app asks nothing online.
        assert!(!complete(&mut game, &art_dir, true));
        assert!(game.art.cover.is_empty() && game.art.hero.is_empty());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn checks_picture_shape_and_minimum_size() {
        assert!(fits(Shape::Portrait, 200, 300));
        assert!(!fits(Shape::Portrait, 400, 400));
        for (w, h) in [(300, 450), (300, 500), (390, 500)] {
            assert!(fits(Shape::Cover, w, h));
        }
        for (w, h) in [(299, 450), (300, 449), (300, 501), (391, 500)] {
            assert!(!fits(Shape::Cover, w, h));
        }
        for (w, h) in [(1280, 800), (1900, 1000)] {
            assert!(fits(Shape::Hero, w, h));
        }
        for (w, h) in [(1279, 750), (1280, 801), (1901, 1000)] {
            assert!(!fits(Shape::Hero, w, h));
        }
    }

    #[test]
    fn decodes_web_art_before_saving_and_limits_height() {
        let dir = std::env::temp_dir().join(format!("vela-web-art-{}", std::process::id()));
        let base = dir.join("cover");
        let mut bytes = Cursor::new(Vec::new());
        image::RgbImage::new(800, 1200).write_to(&mut bytes, image::ImageFormat::Png).unwrap();
        let bytes = bytes.into_inner();
        assert!(save_picture(b"<html>", &base, Shape::Cover).is_none());
        assert!(save_picture(&bytes[..50], &base, Shape::Cover).is_none());
        assert!(save_picture(&bytes, &base, Shape::Hero).is_none());
        let file = save_picture(&bytes, &base, Shape::Cover).unwrap();
        assert_eq!(image::image_dimensions(file).unwrap(), (600, 900));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn misses_expire_after_three_days_and_survive_a_scan() {
        let last = 1_000_000;
        assert!(retry(0, last));
        assert!(!retry(last, last + 259199));
        assert!(retry(last, last + 259200));
        assert!(retry(last, last - 1));
        let dir = std::env::temp_dir().join(format!("vela-misses-{}", std::process::id()));
        let file = dir.join("missed.json");
        let mut game = Game { title: "Blue Sea".into(), ..Default::default() };
        assert!(!complete(&mut game, &dir, false));
        assert!(!file.exists());
        remember(&file, &game.title, false, true);
        let list: HashMap<String, Miss> = crate::store::read_json(&file).unwrap();
        assert_eq!(list[&game.title].cover, 0);
        assert!(list[&game.title].hero > 0);
        remember(&file, &game.title, true, false);
        remember(&file, "Other", true, true);
        assert!(!complete(&mut game, &dir, true));
        let list: HashMap<String, Miss> = crate::store::read_json(&file).unwrap();
        assert_eq!(list.len(), 2);
        assert!(list[&game.title].cover > 0 && list[&game.title].hero > 0);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    #[ignore = "asks the stores, Wikipedia and Bing and prints the chosen addresses"]
    fn finds_art_outside_the_stores() {
        let dir = std::env::temp_dir().join(format!("vela-online-art-{}", std::process::id()));
        let mut missing = vec![];
        for title in ["Mario Kart 8 Deluxe", "Splatoon 3", "Animal Crossing: New Horizons"] {
            println!("{title}:");
            let mut game = Game { title: title.into(), ..Default::default() };
            complete(&mut game, &dir, true);
            if game.art.cover.is_empty() || game.art.hero.is_empty() {
                missing.push((title, game.art));
            }
        }
        let _ = fs::remove_dir_all(dir);
        assert!(missing.is_empty(), "{missing:?}");
    }

    #[test]
    fn a_picture_of_the_player_is_copied_small() {
        let dir = std::env::temp_dir().join("vela-keep-test");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let file = dir.join("mine.png");
        image::RgbImage::from_fn(1500, 2250, |_, _| image::Rgb([9, 90, 200])).save(&file).unwrap();
        let kept = keep(&file, &dir.join("art"), "custom:1").unwrap();
        let size = image::open(&kept).unwrap();
        assert_eq!((size.width(), size.height()), (800, 1200));
        // The player's own file stays where it is, as it is.
        assert_eq!(image::open(&file).unwrap().width(), 1500);
        fs::write(&file, "not a picture").unwrap();
        assert!(keep(&file, &dir.join("art"), "custom:1").is_none());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    #[ignore = "asks the real stores"]
    fn finds_real_covers() {
        for title in ["Hades II", "Grand Theft Auto V Enhanced", "Portal 2 (2011)"] {
            let list = search(title);
            assert!(!list.is_empty(), "{title}");
            println!("{title}: {} covers, first {} {}", list.len(), list[0].title, list[0].url);
        }
        let dir = std::env::temp_dir().join("vela-cover-test");
        let mut game = Game { id: "custom:t".into(), title: "Hades II Deluxe Edition".into(), source: "custom".into(), ..Default::default() };
        assert!(complete(&mut game, &dir, true));
        assert!(Path::new(&game.art.cover).is_file() && Path::new(&game.art.hero).is_file(), "{:?}", game.art);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn finds_the_strong_color() {
        let file = std::env::temp_dir().join("vela-color-test.png");
        image::RgbaImage::from_fn(32, 32, |x, _| image::Rgba(if x < 24 { [40, 40, 42, 255] } else { [200, 30, 20, 255] })).save(&file).unwrap();
        let color = main_color(&file).unwrap();
        let c: Vec<u32> = color.split(' ').map(|x| x.parse().unwrap()).collect();
        assert!(c[0] > 180 && c[1] < 80 && c[2] < 80, "{color}");
        let _ = fs::remove_file(file);
    }
}
