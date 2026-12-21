//! Public store descriptions. The page can be read before the pictures arrive.

use super::{art::{self, Place}, Game};
use crate::store;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::{Path, PathBuf};

#[derive(Default, Deserialize, Serialize)]
pub struct Details {
    short: String,
    about: String,
    developers: Vec<String>,
    publishers: Vec<String>,
    genres: Vec<String>,
    features: Vec<String>,
    release: String,
    score: Option<u64>,
    minimum: String,
    /// The minimum requirements a player checks, as (kind, short value).
    #[serde(default)]
    needs: Vec<(String, String)>,
    link: String,
    pub screenshots: Vec<String>,
    #[serde(default)]
    pub stale: bool,
}

#[derive(Deserialize, Serialize)]
struct Entry {
    lang: String,
    fetched: u64,
    details: Details,
}

fn fresh(fetched: u64, now: u64) -> bool {
    fetched <= now && now - fetched < 7 * 86400
}

fn file(data: &Path, id: &str) -> PathBuf {
    // Store ids contain colons, which Windows reserves for streams.
    let name = if id.bytes().all(|c| c.is_ascii_alphanumeric() || b":-_".contains(&c)) {
        id.replace(':', "-")
    } else {
        art::name_for(id)
    };
    data.join("info").join(format!("{name}.json"))
}

pub fn load(data: &Path, game: &Game, lang: &str, online: bool, refresh: bool) -> Option<Details> {
    let path = file(data, &game.id);
    let cached = store::read_json::<Entry>(&path).filter(|e| e.lang == lang);
    let stale = cached.as_ref().is_none_or(|e| !fresh(e.fetched, store::now()));
    // Serve stale text immediately. A failed refresh leaves it intact.
    if online && stale && (refresh || cached.is_none()) {
        if let Some(details) = fetch(game, lang) {
            let entry = Entry { lang: lang.into(), fetched: store::now(), details };
            let _ = store::write_json(&path, &entry);
            let mut details = entry.details;
            details.needs = needs(&details.minimum);
            return Some(details);
        }
    }
    let mut details = cached?.details;
    details.stale = stale && online && !refresh;
    // Worked out on reading, so pages saved by older versions have them too.
    details.needs = needs(&details.minimum);
    Some(details)
}

/// The Steam number of a game, when its page came from there.
pub fn steam_app(data: &Path, id: &str) -> Option<u64> {
    let link = store::read_json::<Entry>(&file(data, id))?.details.link;
    link.strip_prefix("https://store.steampowered.com/app/")?.split('/').next()?.parse().ok()
}

pub fn screenshot(data: &Path, id: &str, index: usize) -> Option<String> {
    let entry = store::read_json::<Entry>(&file(data, id))?;
    let url = entry.details.screenshots.get(index)?;
    if !image_url(url) {
        return None;
    }
    art::download(url, &art::cache_dir(data))
}

fn fetch(game: &Game, lang: &str) -> Option<Details> {
    let place = match game.id.split_once(':') {
        Some(("steam", id)) => Place::Steam(id.into()),
        Some(("gog", id)) => Place::Gog(id.into()),
        _ => art::find(&game.title)?,
    };
    match place {
        Place::Steam(id) => {
            let id = id.parse::<u64>().ok()?;
            let locale = if lang == "it" { "italian&cc=it" } else { "english&cc=us" };
            let json = art::get_json(&format!("https://store.steampowered.com/api/appdetails?appids={id}&l={locale}"))?;
            steam(&json, &id.to_string())
        }
        Place::Gog(id) => {
            let id = id.parse::<u64>().ok()?;
            let locale = if lang == "it" { "it-IT" } else { "en-US" };
            let json = art::get_json(&format!("https://api.gog.com/products/{id}?expand=description,screenshots&locale={locale}"))?;
            gog(&json)
        }
    }
}

fn steam(json: &Value, id: &str) -> Option<Details> {
    let app = &json[id];
    let d = &app["data"];
    if app["success"] != true || !d.is_object() {
        return None;
    }
    Some(Details {
        short: text(&d["short_description"]),
        about: text(&d["about_the_game"]),
        developers: names(&d["developers"]),
        publishers: names(&d["publishers"]),
        genres: names(&d["genres"]),
        features: names(&d["categories"]),
        release: text(&d["release_date"]["date"]),
        score: d["metacritic"]["score"].as_u64(),
        minimum: text(&d["pc_requirements"]["minimum"]),
        link: format!("https://store.steampowered.com/app/{id}/"),
        screenshots: pictures(&d["screenshots"]),
        ..Default::default()
    })
}

fn gog(d: &Value) -> Option<Details> {
    let desc = &d["description"];
    if !desc.is_object() && !desc.is_string() && !d["title"].is_string() {
        return None;
    }
    let date = d["release_date"].as_str().unwrap_or_default();
    let link = d["links"]["product_card"].as_str().unwrap_or_default();
    Some(Details {
        short: text(&desc["lead"]),
        about: if desc.is_string() { text(desc) } else { text(&desc["full"]) },
        developers: names(d.get("developers").unwrap_or(&d["developer"])),
        publishers: names(d.get("publishers").unwrap_or(&d["publisher"])),
        genres: names(&d["genres"]),
        features: names(&d["features"]),
        release: date.split(['T', ' ']).next().unwrap_or_default().into(),
        link: if store_link(link) { link.into() } else { String::new() },
        screenshots: pictures(&d["screenshots"]),
        ..Default::default()
    })
}

/// The parts of a store's requirements worth reading from a sofa: processor,
/// memory, graphics, storage and system, one short value each. Everything
/// else (DirectX, sound card, notes, legal text) is left out.
fn needs(minimum: &str) -> Vec<(String, String)> {
    const KINDS: [(&str, &[&str]); 5] = [
        ("cpu", &["processor", "processore", "cpu"]),
        ("ram", &["memory", "memoria", "ram", "system memory", "memoria ram"]),
        ("gpu", &["graphics", "scheda video", "video card", "graphics card", "video", "gpu", "grafica"]),
        ("disk", &["storage", "archiviazione", "hard drive", "hard disk", "hard disk space", "disk space", "memoria su disco", "spazio su disco"]),
        ("os", &["os", "sistema operativo", "operating system", "supported os"]),
    ];
    let kind = |label: &str| {
        let label = label.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase();
        KINDS.iter().position(|(_, names)| names.contains(&label.as_str()))
    };
    let mut found: [Option<String>; 5] = Default::default();
    let mut lines = minimum.lines().peekable();
    while let Some(line) = lines.next() {
        // "Memory: 8 GB RAM", or the label alone with its value on the next line.
        let (label, value) = match line.split_once(':') {
            Some((label, value)) if !value.trim().is_empty() => (label, value),
            Some((label, _)) => (label, ""),
            None => (line, ""),
        };
        let Some(k) = kind(label) else { continue };
        let value = if value.is_empty() {
            match lines.peek() {
                Some(next) if !next.contains(':') && kind(next).is_none() => lines.next().unwrap_or_default(),
                _ => continue,
            }
        } else {
            value
        };
        let value = short(value);
        if found[k].is_none() && !value.is_empty() {
            found[k] = Some(value);
        }
    }
    KINDS.iter().zip(found).filter_map(|((id, _), value)| Some((id.to_string(), value?))).collect()
}

/// One requirement without marks, brackets and the words its label already says.
fn short(value: &str) -> String {
    let mut out = String::new();
    let mut depth = 0;
    for c in value.chars() {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth = (depth - 1).max(0),
            '®' | '™' => {}
            _ if depth == 0 => out.push(c),
            _ => {}
        }
    }
    let mut out = out.split_whitespace().collect::<Vec<_>>().join(" ").replace(" ,", ",");
    for tail in [" available space", " di spazio disponibile", " di RAM", " RAM"] {
        if let Some(cut) = out.strip_suffix(tail) {
            out = cut.into();
        }
    }
    let out = out.trim_matches(|c: char| c.is_whitespace() || matches!(c, '.' | ',' | ';' | ':'));
    if out.chars().count() <= 90 {
        return out.into();
    }
    // Too long for one glance: stop at the last whole word.
    let head: String = out.chars().take(88).collect();
    format!("{}…", head.rsplit_once(' ').map_or(head.as_str(), |(h, _)| h).trim_end_matches([',', ';', '/']))
}

pub fn store_link(url: &str) -> bool {
    url.starts_with("https://store.steampowered.com/app/") || url.starts_with("https://www.gog.com/game/")
        || url.starts_with("https://www.gog.com/en/game/") || url.starts_with("https://www.gog.com/it/game/")
}

pub(super) fn image_url(url: &str) -> bool {
    let Ok(url) = tauri::Url::parse(url) else { return false };
    url.scheme() == "https" && url.host_str().is_some_and(|host| {
        [".steamstatic.com", ".steamusercontent.com", ".gog-statics.com", ".gog.com"].iter().any(|suffix| host.ends_with(suffix))
    })
}

fn pictures(list: &Value) -> Vec<String> {
    list.as_array().into_iter().flatten().filter_map(|s| {
        let path = s["path_full"].as_str().or_else(|| s["image"].as_str()).or_else(|| s.as_str())?;
        let path = path.replace("{formatter}", "");
        let url = if path.starts_with("//") { format!("https:{path}") } else { path };
        image_url(&url).then_some(url)
    }).take(6).collect()
}

fn names(value: &Value) -> Vec<String> {
    let items = value.as_array().map(Vec::as_slice).unwrap_or_else(|| std::slice::from_ref(value));
    items.iter().map(|v| text(v.get("description").or_else(|| v.get("name")).unwrap_or(v))).filter(|s| !s.is_empty()).collect()
}

fn entity(code: &str) -> Option<char> {
    Some(match code {
        "amp" => '&', "lt" => '<', "gt" => '>', "quot" => '"', "apos" => '\'', "nbsp" => ' ',
        "ndash" => '–', "mdash" => '—', "hellip" => '…', "rsquo" => '’', "lsquo" => '‘',
        "ldquo" => '“', "rdquo" => '”', "trade" => '™', "reg" => '®', "copy" => '©',
        "agrave" => 'à', "egrave" => 'è', "eacute" => 'é', "igrave" => 'ì', "ograve" => 'ò', "ugrave" => 'ù',
        _ => {
            let n = code.strip_prefix('#')?;
            let n = if let Some(hex) = n.strip_prefix(['x', 'X']) { u32::from_str_radix(hex, 16).ok()? } else { n.parse().ok()? };
            char::from_u32(n).filter(|c| !c.is_control())?
        }
    })
}

// Decode entities after removing markup. The view always renders a text node.
pub(super) fn text(value: &Value) -> String {
    let mut rest = value.as_str().unwrap_or_default();
    let mut out = String::new();
    let mut hidden = String::new();
    while let Some(c) = rest.chars().next() {
        rest = &rest[c.len_utf8()..];
        if c == '<' && rest.starts_with(|c: char| c.is_ascii_alphabetic() || matches!(c, '/' | '!')) {
            if let Some((tag, tail)) = rest.split_once('>') {
                rest = tail;
                let tag = tag.split_whitespace().next().unwrap_or_default().trim_end_matches('/').to_ascii_lowercase();
                match tag.as_str() {
                    "style" | "script" => hidden = format!("/{tag}"),
                    _ if tag == hidden => hidden.clear(),
                    _ if matches!(tag.trim_start_matches('/'), "br" | "p" | "li" | "div" | "h1" | "h2" | "h3" | "h4" | "tr") => out.push('\n'),
                    _ => {}
                }
                continue;
            }
        }
        if !hidden.is_empty() {
            continue;
        }
        if c == '&' {
            if let Some(len) = rest.bytes().take(12).position(|b| b == b';') {
                if let Some(ch) = entity(&rest[..len]) {
                    out.push(ch);
                    rest = &rest[len + 1..];
                    continue;
                }
            }
        }
        out.push(c);
    }
    out.lines().map(str::trim).filter(|s| !s.is_empty()).collect::<Vec<_>>().join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn refresh_after_seven_days() {
        assert!(fresh(10, 10 + 604799));
        assert!(!fresh(10, 10 + 604800));
        assert!(!fresh(10, 9));
        assert_eq!(file(Path::new("root"), "steam:42"), Path::new("root/info/steam-42.json"));
        assert_eq!(file(Path::new("root"), "../bad").parent(), Some(Path::new("root/info")));
    }

    #[test]
    fn stale_pages_are_readable_offline_and_before_refresh() {
        let data = std::env::temp_dir().join(format!("vela-info-{}", std::process::id()));
        let game = Game { id: "steam:42".into(), ..Default::default() };
        let details = Details { short: "Offline".into(), ..Default::default() };
        let path = file(&data, &game.id);
        store::write_json(&path, &Entry { lang: "it".into(), fetched: 0, details }).unwrap();
        let offline = load(&data, &game, "it", false, false).unwrap();
        assert_eq!(offline.short, "Offline");
        assert!(!offline.stale);
        assert!(load(&data, &game, "it", true, false).unwrap().stale);
        assert!(load(&data, &game, "en", false, false).is_none());
        std::fs::remove_file(path).unwrap();
        let _ = std::fs::remove_dir(data.join("info"));
        let _ = std::fs::remove_dir(data);
    }

    #[test]
    fn steam_page() {
        let json = json!({"42":{"success":true,"data":{
            "short_description":"Rock &amp; roll","about_the_game":"<p>First</p><script>hidden</script>Second",
            "developers":["A"],"publishers":["B"],"genres":[{"description":"Sport"}],
            "categories":[{"description":"Online"}],"release_date":{"date":"12 Mar 2020"},
            "metacritic":{"score":83},"pc_requirements":{"minimum":"<b>RAM</b><br>4 GB"},
            "screenshots":[{"path_full":"https://cdn.steamstatic.com/a.jpg"}]
        }}});
        let d = steam(&json, "42").unwrap();
        assert_eq!(d.short, "Rock & roll");
        assert_eq!(d.about, "First\nSecond");
        assert_eq!(d.developers, ["A"]);
        assert_eq!(d.publishers, ["B"]);
        assert_eq!(d.genres, ["Sport"]);
        assert_eq!(d.features, ["Online"]);
        assert_eq!(d.release, "12 Mar 2020");
        assert_eq!(d.score, Some(83));
        assert_eq!(d.minimum, "RAM\n4 GB");
        assert!(store_link(&d.link));
        assert_eq!(d.screenshots.len(), 1);
        assert!(steam(&json, "43").is_none());
    }

    #[test]
    fn gog_page() {
        let d = gog(&json!({
            "description":{"lead":"Citt&agrave;","full":"<p>Una &#xE8; &#38; due</p>"},
            "developer":{"name":"Studio"},"release_date":"2022-10-10T00:00:00",
            "links":{"product_card":"https://www.gog.com/en/game/example"},
            "screenshots":[{"image":"//images.gog-statics.com/example{formatter}.jpg"}]
        })).unwrap();
        assert_eq!(d.short, "Città");
        assert_eq!(d.about, "Una è & due");
        assert_eq!(d.release, "2022-10-10");
        assert_eq!(d.developers, ["Studio"]);
        assert!(store_link(&d.link));
        assert_eq!(d.screenshots, ["https://images.gog-statics.com/example.jpg"]);
        assert!(!store_link("https://www.gog.com.example/game/test"));
        assert!(gog(&json!({})).is_none());
    }

    #[test]
    fn requirements_become_five_short_facts() {
        let pairs = |s: &str| needs(s).into_iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>();
        let html = json!("<strong>Minimum:</strong><br><ul class=\"bb_ul\"><li>Requires a 64-bit processor and operating system<br></li><li><strong>OS *:</strong> Windows® 10 (64-bit)<br></li><li><strong>Processor:</strong> Intel® Core™ i5-8400 / AMD Ryzen 5 1600<br></li><li><strong>Memory:</strong> 8 GB RAM<br></li><li><strong>Graphics:</strong> NVIDIA GTX 1060 (6 GB)<br></li><li><strong>DirectX:</strong> Version 12<br></li><li><strong>Storage:</strong> 50 GB available space<br></li><li><strong>Additional Notes:</strong> SSD: recommended</li></ul>");
        assert_eq!(pairs(&text(&html)), ["cpu=Intel Core i5-8400 / AMD Ryzen 5 1600", "ram=8 GB", "gpu=NVIDIA GTX 1060", "disk=50 GB", "os=Windows 10"]);
        let it = "Minimi:\nSistema operativo *: Windows 7\nProcessore: Dual Core\nMemoria: 4 GB di RAM\nScheda video: Intel HD 4000\nArchiviazione: 2 GB di spazio disponibile\nScheda audio: qualsiasi";
        assert_eq!(pairs(it), ["cpu=Dual Core", "ram=4 GB", "gpu=Intel HD 4000", "disk=2 GB", "os=Windows 7"]);
        assert_eq!(pairs("RAM\n4 GB"), ["ram=4 GB"]);
        assert_eq!(pairs("Processor:\nMemory: 1 GB"), ["ram=1 GB"]);
        assert!(needs("A computer that works.").is_empty() && needs("").is_empty());
        assert!(short(&"word ".repeat(60)).chars().count() <= 90);
    }

    #[test]
    fn only_store_pictures() {
        assert!(!image_url("https://cdn.steamstatic.com.example/x"));
        assert!(!image_url("http://images.gog.com/a"));
        let list = vec!["https://cdn.steamstatic.com/a.jpg"; 8];
        assert_eq!(pictures(&json!(list)).len(), 6);
    }
}
