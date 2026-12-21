//! What a store page shows beside the description: what players think, how many
//! are playing now, the latest news and, for Steam games, the player's own
//! achievements. Everything is public or already on this PC: no account, no
//! key, and only the number of the game ever leaves the computer.

use super::{art, info, steam, Game};
use crate::store;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{fs, path::{Path, PathBuf}, thread};

#[derive(Default, Clone, Deserialize, Serialize)]
pub struct Live {
    /// Playing right now, all over the world.
    players: Option<u64>,
    /// "Very positive", in the player's language.
    verdict: String,
    /// Out of 100.
    positive: Option<u64>,
    votes: u64,
    reviews: Vec<Review>,
    pub news: Vec<News>,
    #[serde(default)]
    clip: String,
    #[serde(skip_deserializing, default)]
    pub trophies: Option<Trophies>,
}

#[derive(Clone, Deserialize, Serialize)]
struct Review {
    text: String,
    good: bool,
    hours: u64,
}

#[derive(Clone, Deserialize, Serialize)]
pub struct News {
    title: String,
    date: u64,
    text: String,
    pub picture: String,
}

#[derive(Clone, Serialize)]
pub struct Trophies {
    done: u64,
    total: u64,
    pub list: Vec<Trophy>,
}

#[derive(Clone, Serialize)]
pub struct Trophy {
    name: String,
    text: String,
    done: bool,
    pub picture: String,
}

#[derive(Deserialize, Serialize)]
struct Entry {
    lang: String,
    fetched: u64,
    live: Live,
}

const FRESH: u64 = 3600;

/// Everything there is about a game. `app` is its Steam number, found by the
/// description page: games of other stores have one too when Steam sells them.
pub fn load(data: &Path, game: &Game, app: Option<u64>, lang: &str, online: bool) -> Live {
    let mut live = app.map(|app| public(data, app, lang, online)).unwrap_or_default();
    if let ("steam", Some(app)) = (game.source.as_str(), app) {
        live.trophies = trophies(app);
    }
    live
}

fn public(data: &Path, app: u64, lang: &str, online: bool) -> Live {
    let path = data.join("info").join(format!("page-{app}.json"));
    let saved = store::read_json::<Entry>(&path).filter(|e| e.lang == lang);
    let now = store::now();
    if !online || saved.as_ref().is_some_and(|e| e.fetched <= now && now - e.fetched < FRESH) {
        return saved.map(|e| e.live).unwrap_or_default();
    }
    let live = fetch(app, lang);
    // Without internet the last answer is better than an empty page.
    if live.votes == 0 && live.news.is_empty() && live.players.is_none() {
        return saved.map(|e| e.live).unwrap_or_default();
    }
    let entry = Entry { lang: lang.into(), fetched: now, live };
    let _ = store::write_json(&path, &entry);
    entry.live
}

fn fetch(app: u64, lang: &str) -> Live {
    let language = if lang == "it" { "italian" } else { "english" };
    thread::scope(|s| {
        let players = s.spawn(move || art::get_json(&format!("https://api.steampowered.com/ISteamUserStats/GetNumberOfCurrentPlayers/v1/?appid={app}")));
        let news = s.spawn(move || art::get_json(&format!("https://store.steampowered.com/events/ajaxgetpartnereventspageable/?clan_accountid=0&appid={app}&offset=0&count=3&l={language}")));
        let words = s.spawn(move || {
            let ask = |language: &str| art::get_json(&format!("https://store.steampowered.com/ajaxappreviews/{app}?language={language}&num_per_page=20")).unwrap_or_default();
            let mut list = reviews(&ask(language));
            if list.len() < 3 && language != "english" {
                list.extend(reviews(&ask("english")));
            }
            list.truncate(3);
            list
        });
        let sheet = art::store_item(app, language).unwrap_or_default();
        let sum = &sheet["reviews"]["summary_filtered"];
        Live {
            players: players.join().ok().flatten().and_then(|v| v["response"]["player_count"].as_u64()),
            verdict: sum["review_score_label"].as_str().unwrap_or_default().into(),
            positive: sum["percent_positive"].as_u64().filter(|_| sum["review_count"].as_u64().unwrap_or(0) >= 10),
            votes: sum["review_count"].as_u64().unwrap_or(0),
            reviews: words.join().unwrap_or_default(),
            news: news.join().ok().flatten().map(|v| headlines(&v, language == "italian")).unwrap_or_default(),
            clip: clip_of(&sheet),
            trophies: None,
        }
    })
}

/// Reviews with something to say: no one-word jokes, no drawings made of signs.
fn reviews(json: &Value) -> Vec<Review> {
    json["reviews"].as_array().into_iter().flatten().filter_map(|r| {
        let text = plain(r["review"].as_str()?);
        let letters = text.chars().filter(|c| c.is_alphabetic() || c.is_whitespace()).count();
        let long = text.chars().count();
        // Marked with a language is not always written in it: another alphabet cannot be read here.
        let foreign = text.chars().filter(|c| c.is_alphabetic() && *c > '\u{24f}').count();
        ((60..=1500).contains(&long) && letters * 10 >= long * 8 && foreign * 20 < long).then(|| Review {
            good: r["voted_up"].as_bool().unwrap_or(false),
            hours: r["author"]["playtime_forever"].as_u64().unwrap_or(0) / 60,
            text,
        })
    }).collect()
}

/// The posts of a game's own news page, in the player's language when the
/// studio wrote them in it, each with the cover Steam shows.
fn headlines(json: &Value, italian: bool) -> Vec<News> {
    json["events"].as_array().into_iter().flatten().filter_map(|e| {
        let post = &e["announcement_body"];
        let title = post["headline"].as_str().or_else(|| e["event_name"].as_str()).filter(|t| !t.trim().is_empty())?;
        let raw = post["body"].as_str().unwrap_or_default();
        let more: Value = e["jsondata"].as_str().and_then(|j| serde_json::from_str(j).ok()).unwrap_or_default();
        // One picture for each language, English first, Italian fifth.
        let cover = ["localized_capsule_image", "localized_title_image"].iter().find_map(|kind| {
            let list = &more[kind];
            list[if italian { 4 } else { 0 }].as_str().filter(|n| !n.is_empty()).or_else(|| list[0].as_str())
        });
        let group = post["clanid"].as_str().map(str::to_string).or_else(|| post["clanid"].as_u64().map(|n| n.to_string())).unwrap_or_default();
        let picture = cover.filter(|c| picture_name(c) && !group.is_empty() && group.bytes().all(|b| b.is_ascii_digit()))
            .map(|c| format!("https://clan.akamai.steamstatic.com/images/{group}/{c}"))
            .unwrap_or_else(|| first_picture(raw));
        Some(News { title: title.trim().into(), date: post["posttime"].as_u64().unwrap_or(0), text: plain(raw).chars().take(6000).collect(), picture })
    }).take(3).collect()
}

fn picture_name(name: &str) -> bool {
    !name.contains("..") && name.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b)) && [".png", ".jpg", ".jpeg", ".webp"].iter().any(|e| name.ends_with(e))
}

/// Steam's own markup keeps its pictures as "{STEAM_CLAN_IMAGE}/group/file.png".
fn first_picture(raw: &str) -> String {
    const MARK: &str = "{STEAM_CLAN_IMAGE}/";
    let Some(at) = raw.find(MARK) else { return String::new() };
    let path: String = raw[at + MARK.len()..].chars().take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '/' | '.' | '_' | '-')).collect();
    match path.split_once('/') {
        Some((group, name)) if picture_name(name) && group.bytes().all(|b| b.is_ascii_digit()) => format!("https://clan.akamai.steamstatic.com/images/{path}"),
        _ => String::new(),
    }
}

/// Some achievements name a picture that only the Steam program can open; the
/// same file is on its public server.
fn badge(url: &str) -> String {
    let url = match url.strip_prefix("https://steamloopback.host/clientassets/achievements/") {
        Some(rest) => format!("https://shared.steamstatic.com/community_assets/images/apps/{rest}"),
        None => url.to_string(),
    };
    if info::image_url(&url) { url } else { String::new() }
}

/// Text without Steam's [b]tags[/b], picture addresses and web markup.
fn plain(raw: &str) -> String {
    let mut out = String::new();
    let mut rest = raw;
    while let Some(c) = rest.chars().next() {
        rest = &rest[c.len_utf8()..];
        if c == '[' {
            if let Some((tag, tail)) = rest.split_once(']') {
                let name: String = tag.trim_start_matches('/').chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '*').collect::<String>().to_ascii_lowercase();
                const TAGS: [&str; 22] = ["b", "i", "u", "p", "h1", "h2", "h3", "h4", "h5", "url", "img", "list", "olist", "*", "quote", "spoiler", "strike", "code", "table", "tr", "td", "previewyoutube"];
                if tag.len() < 400 && (TAGS.contains(&name.as_str()) || matches!(name.as_str(), "carousel" | "hr" | "noparse" | "th" | "video" | "dynamiclink" | "expand")) {
                    rest = tail;
                    if name == "img" && !tag.starts_with('/') {
                        rest = rest.split_once("[/img]").map_or(rest, |(_, after)| after);
                    }
                    if matches!(name.as_str(), "p" | "h1" | "h2" | "h3" | "h4" | "h5" | "*" | "tr" | "list" | "hr") {
                        out.push('\n');
                    }
                    continue;
                }
            }
        }
        out.push(c);
    }
    info::text(&Value::String(out.replace('\n', "<br>")))
}

fn clip_of(sheet: &Value) -> String {
    let small = &sheet["trailers"]["highlights"][0]["microtrailer"];
    small.as_array().into_iter().flatten()
        .find(|v| v["type"] == "video/mp4")
        .and_then(|v| v["filename"].as_str())
        .filter(|f| f.ends_with(".mp4") && !f.contains("..") && f.bytes().all(|b| b.is_ascii_alphanumeric() || b"/._-".contains(&b)))
        .unwrap_or_default()
        .into()
}

/// The few seconds of the game in motion that stores show, silent. Kept like a
/// picture, so it is fetched once.
pub fn clip(data: &Path, app: u64) -> Option<Vec<u8>> {
    let entry = store::read_json::<Entry>(&data.join("info").join(format!("page-{app}.json")))?;
    if entry.live.clip.is_empty() {
        return None;
    }
    let url = format!("https://video.akamai.steamstatic.com/store_trailers/{}", entry.live.clip);
    let file = art::cache_dir(data).join(art::name_for(&url)).with_extension("mp4");
    if let Ok(bytes) = fs::read(&file) {
        return Some(bytes);
    }
    let bytes = art::get_bytes(&url)?;
    // Trust the content, not the address.
    if bytes.get(4..8) != Some(b"ftyp") {
        return None;
    }
    fs::create_dir_all(art::cache_dir(data)).ok()?;
    let _ = fs::write(&file, &bytes);
    Some(bytes)
}

/// Steam keeps the player's achievements on this PC, for the last account used.
fn trophies(app: u64) -> Option<Trophies> {
    let users = fs::read_dir(steam::root()?.join("userdata")).ok()?;
    let file: PathBuf = users.flatten()
        .map(|u| u.path().join("config").join("librarycache").join(format!("{app}.json")))
        .filter(|f| f.is_file())
        .max_by_key(|f| f.metadata().and_then(|m| m.modified()).ok())?;
    read_trophies(&store::read_json::<Value>(&file)?)
}

fn read_trophies(json: &Value) -> Option<Trophies> {
    let data = &json.as_array()?.iter().find(|p| p[0] == "achievements")?[1]["data"];
    let total = data["nTotal"].as_u64().filter(|n| *n > 0)?;
    let take = |list: &str, done: bool, n: usize| -> Vec<Trophy> {
        data[list].as_array().into_iter().flatten().filter(|a| !a["bHidden"].as_bool().unwrap_or(false)).take(n).map(|a| Trophy {
            name: a["strName"].as_str().unwrap_or_default().into(),
            text: a["strDescription"].as_str().unwrap_or_default().into(),
            picture: a["strImage"].as_str().map(badge).unwrap_or_default(),
            done,
        }).filter(|a| !a.name.is_empty()).collect()
    };
    // The ones earned first, then the next to try.
    let mut list = take("vecHighlight", true, 4);
    let left = 8 - list.len();
    list.extend(take("vecUnachieved", false, left));
    Some(Trophies { done: data["nAchieved"].as_u64().unwrap_or(0), total, list })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// Asks the real store: `cargo test live_page -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn live_page() {
        for app in [1145360, 1677740] {
            let live = fetch(app, "it");
            println!("{app}: {:?} giocano, {} {:?}% su {}, clip {:?}", live.players, live.verdict, live.positive, live.votes, live.clip);
            for r in &live.reviews { println!("  {} {}h {}", r.good, r.hours, r.text.chars().take(90).collect::<String>().replace('\n', " / ")); }
            for n in &live.news { assert!(art::get_bytes(&n.picture).is_some_and(|b| image::guess_format(&b).is_ok())); println!("  {} | {} | {}", n.title, n.picture, n.text.chars().take(120).collect::<String>().replace('\n', " / ")); }
            assert!(live.votes > 0 && !live.clip.is_empty());
        }
        if let Some(t) = trophies(1677740) {
            println!("obiettivi {} su {}", t.done, t.total);
            assert!(t.list.iter().all(|a| art::get_bytes(&a.picture).is_some()));
        }
    }

    #[test]
    fn reviews_keep_the_ones_that_say_something() {
        let good = "A calm game about lanterns and long roads, with a story that stays with you.";
        let list = reviews(&json!({"reviews": [
            {"review": "10/10", "voted_up": true},
            {"review": "⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿", "voted_up": true},
            {"review": "Это очень хорошая игра про фонари и длинные дороги, история остаётся с тобой надолго.", "voted_up": true},
            {"review": format!("[b]{good}[/b]"), "voted_up": false, "author": {"playtime_forever": 125}},
        ]}));
        assert_eq!(list.len(), 1);
        assert_eq!((list[0].text.as_str(), list[0].good, list[0].hours), (good, false, 2));
    }

    #[test]
    fn news_lose_their_markup_and_keep_one_picture() {
        let event = |title: &str, more: &str| json!({"event_name": title, "jsondata": more, "announcement_body": {"headline": title, "posttime": 5, "clanid": "12",
            "body": "[img]{STEAM_CLAN_IMAGE}/12/ab.png[/img][p]Hello &amp; [url=https://x.y]welcome[/url][/p][list][*]One [new][/list]"}});
        let page = json!({"events": [event(" Patch 2 ", "{}"), event("B", r#"{"localized_capsule_image":["en.png",null,null,null,"it.png"]}"#), event("C", r#"{"localized_capsule_image":["../x.png"]}"#), event("", "")]});
        let news = headlines(&page, true);
        assert_eq!(news.len(), 3);
        assert_eq!((news[0].title.as_str(), news[0].date), ("Patch 2", 5));
        assert_eq!(news[0].text, "Hello & welcome\nOne [new]");
        assert_eq!(news[0].picture, "https://clan.akamai.steamstatic.com/images/12/ab.png");
        assert!(news[1].picture.ends_with("/12/it.png") && headlines(&page, false)[1].picture.ends_with("/12/en.png"));
        assert!(news[2].picture.ends_with("/12/ab.png"));
        assert_eq!(first_picture("{STEAM_CLAN_IMAGE}/12/../x.png"), "");
        assert_eq!(first_picture("nothing"), "");
        assert_eq!(badge("https://steamloopback.host/clientassets/achievements/7/a.jpg"), "https://shared.steamstatic.com/community_assets/images/apps/7/a.jpg");
        assert_eq!(badge("https://example.com/a.jpg"), "");
    }

    #[test]
    fn only_a_plain_clip_address_is_used() {
        let sheet = |name: &str| json!({"trailers": {"highlights": [{"microtrailer": [{"filename": "1/a.webm", "type": "video/webm"}, {"filename": name, "type": "video/mp4"}]}]}});
        assert_eq!(clip_of(&sheet("1/2/microtrailer.mp4")), "1/2/microtrailer.mp4");
        assert_eq!(clip_of(&sheet("../x.mp4")), "");
        assert_eq!(clip_of(&sheet("1/x.mp4?host=y")), "");
        assert_eq!(clip_of(&json!({})), "");
    }

    #[test]
    fn achievements_put_the_earned_ones_first() {
        let item = |name: &str, hidden: bool| json!({"strName": name, "strDescription": "d", "bHidden": hidden, "strImage": "https://shared.steamstatic.com/a.jpg"});
        let t = read_trophies(&json!([["badge", {}], ["achievements", {"data": {"nTotal": 9, "nAchieved": 1, "vecHighlight": [item("Won", false)], "vecUnachieved": [item("Secret", true), item("Next", false)]}}]])).unwrap();
        assert_eq!((t.done, t.total), (1, 9));
        assert_eq!(t.list.iter().map(|a| (a.name.as_str(), a.done)).collect::<Vec<_>>(), [("Won", true), ("Next", false)]);
        assert!(read_trophies(&json!([["achievements", {"data": {"nTotal": 0}}]])).is_none());
        assert!(read_trophies(&json!({})).is_none());
    }
}
