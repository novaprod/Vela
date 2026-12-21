//! Reader for Valve's text format (`.vdf`, `.acf`).

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Vdf {
    Text(String),
    Map(HashMap<String, Vdf>),
}

impl Vdf {
    /// Keys are matched without looking at upper or lower case, as Steam does.
    pub fn get(&self, key: &str) -> Option<&Vdf> {
        match self {
            Vdf::Map(map) => map.get(&key.to_lowercase()),
            Vdf::Text(_) => None,
        }
    }
    pub fn at(&self, path: &[&str]) -> Option<&Vdf> {
        path.iter().try_fold(self, |node, key| node.get(key))
    }
    pub fn text(&self, key: &str) -> &str {
        match self.get(key) {
            Some(Vdf::Text(t)) => t,
            _ => "",
        }
    }
    pub fn entries(&self) -> impl Iterator<Item = (&String, &Vdf)> {
        match self {
            Vdf::Map(map) => Some(map.iter()),
            Vdf::Text(_) => None,
        }
        .into_iter()
        .flatten()
    }
}

pub fn parse(src: &str) -> Vdf {
    let mut chars = src.chars().peekable();
    block(&mut chars, 0)
}

fn block(chars: &mut std::iter::Peekable<std::str::Chars>, depth: u8) -> Vdf {
    let mut map = HashMap::new();
    let mut key: Option<String> = None;
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                let mut text = String::new();
                while let Some(c) = chars.next() {
                    match c {
                        '"' => break,
                        '\\' => match chars.next() {
                            Some('n') => text.push('\n'),
                            Some('t') => text.push('\t'),
                            Some(other) => text.push(other),
                            None => break,
                        },
                        _ => text.push(c),
                    }
                }
                match key.take() {
                    Some(k) => {
                        map.insert(k, Vdf::Text(text));
                    }
                    None => key = Some(text.to_lowercase()),
                }
            }
            '{' if depth < 64 => {
                let inner = block(chars, depth + 1);
                if let Some(k) = key.take() {
                    map.insert(k, inner);
                }
            }
            '}' => break,
            '/' if chars.peek() == Some(&'/') => {
                for c in chars.by_ref() {
                    if c == '\n' {
                        break;
                    }
                }
            }
            _ => {}
        }
    }
    Vdf::Map(map)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_nested_values() {
        let v = parse("\"AppState\" { \"appid\" \"10\" // note\n \"name\" \"A \\\"B\\\"\" \"Sub\" { \"p\" \"C:\\\\Games\" } }");
        let app = v.get("appstate").unwrap();
        assert_eq!(app.text("AppID"), "10");
        assert_eq!(app.text("name"), "A \"B\"");
        assert_eq!(v.at(&["AppState", "sub"]).unwrap().text("p"), r"C:\Games");
    }

    #[test]
    fn broken_files_do_not_panic() {
        for s in ["", "{", "}", "\"a", "\"a\" {", "\"a\" \"b\\"] {
            parse(s);
        }
    }
}
