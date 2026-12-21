//! Games installed by the Xbox app. Each drive that holds games has a small
//! `.GamingRoot` file pointing at the folder.

use super::{Game, Launch};
use std::{
    fs,
    path::{Path, PathBuf},
};
use windows::{
    core::{HSTRING, PWSTR},
    Win32::Storage::Packaging::Appx::{PackageFamilyNameFromId, PACKAGE_ID},
};

pub fn installed() -> bool {
    std::env::var("LOCALAPPDATA").is_ok_and(|l| Path::new(&l).join(r"Packages\Microsoft.GamingApp_8wekyb3d8bbwe").is_dir())
}

pub fn games() -> Vec<Game> {
    let mut out = vec![];
    for letter in b'C'..=b'Z' {
        let drive = PathBuf::from(format!("{}:\\", letter as char));
        let Some(folder) = fs::read(drive.join(".GamingRoot")).ok().and_then(|b| gaming_root(&b)) else { continue };
        for entry in fs::read_dir(drive.join(folder)).into_iter().flatten().flatten() {
            let content = entry.path().join("Content");
            if !is_game_folder(&content) {
                continue;
            }
            let Ok(xml) = fs::read_to_string(content.join("MicrosoftGame.config")) else { continue };
            if let Some(game) = read(&xml, &content, &entry.file_name().to_string_lossy()) {
                out.push(game);
            }
        }
    }
    out
}

/// Store games bring a `MicrosoftGame.config` in their package folder; Store apps do not.
pub(crate) fn is_game_folder(dir: &Path) -> bool {
    dir.join("MicrosoftGame.config").is_file()
}

fn read(xml: &str, content: &Path, folder: &str) -> Option<Game> {
    let identity = tag(xml, "Identity")?;
    let family = family_name(&attr(identity, "Name")?, &attr(identity, "Publisher")?)?;
    let program = tag(xml, "Executable")?;
    let app = attr(program, "Id").unwrap_or_else(|| "Game".into());
    let visuals = tag(xml, "ShellVisuals").unwrap_or_default();
    let title = attr(visuals, "DefaultDisplayName").filter(|t| !t.starts_with("ms-resource")).unwrap_or_else(|| folder.to_string());
    let art = super::art::Art {
        icon: attr(visuals, "Square480x480Logo")
            .or_else(|| attr(visuals, "StoreLogo"))
            .map(|f| content.join(f))
            .filter(|p| p.is_file())
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default(),
        ..Default::default()
    };
    Some(Game {
        id: format!("xbox:{family}"),
        title,
        source: "xbox".into(),
        dir: content.to_string_lossy().into_owned(),
        exe: attr(program, "Name").map(|n| content.join(n).to_string_lossy().into_owned()).unwrap_or_default(),
        launch: Launch::uri(format!("shell:AppsFolder\\{family}!{app}")),
        art,
        ..Default::default()
    })
}

fn gaming_root(bytes: &[u8]) -> Option<String> {
    let body = bytes.strip_prefix(b"RGBX")?.get(4..)?;
    let wide: Vec<u16> = body.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|c| *c != 0).collect();
    let folder = String::from_utf16_lossy(&wide);
    (!folder.is_empty()).then_some(folder)
}

/// Everything inside `<Name ... >`.
fn tag<'a>(xml: &'a str, name: &str) -> Option<&'a str> {
    let open = format!("<{name} ");
    let start = xml.find(&open).or_else(|| xml.find(&format!("<{name}\n"))).or_else(|| xml.find(&format!("<{name}\r")))?;
    let body = &xml[start + open.len()..];
    Some(&body[..body.find('>')?])
}

fn attr(tag: &str, name: &str) -> Option<String> {
    let mut rest = tag;
    while let Some(at) = rest.find(name) {
        let before = rest[..at].chars().next_back();
        let after = rest[at + name.len()..].trim_start();
        if before.is_none_or(char::is_whitespace) && after.starts_with('=') {
            let value = after[1..].trim_start();
            let quote = value.chars().next()?;
            let body = &value[1..];
            let text = &body[..body.find(quote)?];
            return (!text.is_empty()).then(|| text.replace("&apos;", "'").replace("&quot;", "\"").replace("&amp;", "&"));
        }
        rest = &rest[at + name.len()..];
    }
    None
}

fn family_name(name: &str, publisher: &str) -> Option<String> {
    let (name, publisher) = (HSTRING::from(name), HSTRING::from(publisher));
    let id = PACKAGE_ID { name: PWSTR(name.as_ptr() as _), publisher: PWSTR(publisher.as_ptr() as _), ..Default::default() };
    let mut buf = [0u16; 128];
    let mut len = buf.len() as u32;
    let result = unsafe { PackageFamilyNameFromId(&id, &mut len, PWSTR(buf.as_mut_ptr())) };
    (result.0 == 0 && len > 1).then(|| String::from_utf16_lossy(&buf[..len as usize - 1]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_game_config() {
        let xml = r#"<Game configVersion="1"><Identity Name="Studio.Nice" Publisher="CN=ABC" Version="1.0"/>
            <ExecutableList><Executable Name="Nice.exe" Id="Game" /></ExecutableList>
            <ShellVisuals DefaultDisplayName="Nice &amp; Easy" StoreLogo="x.png"/></Game>"#;
        let game = read(xml, Path::new(r"C:\XboxGames\Nice\Content"), "Nice").unwrap();
        assert_eq!(game.title, "Nice & Easy");
        assert!(game.id.starts_with("xbox:Studio.Nice_"));
        assert!(matches!(game.launch, Launch::Uri { target } if target.ends_with("!Game")));
    }

    #[test]
    fn microsoft_publisher_hash() {
        let p = "CN=Microsoft Corporation, O=Microsoft Corporation, L=Redmond, S=Washington, C=US";
        assert_eq!(family_name("Microsoft.GamingApp", p).unwrap(), "Microsoft.GamingApp_8wekyb3d8bbwe");
    }

    #[test]
    fn reads_gaming_root() {
        let mut b = b"RGBX\x01\x00\x00\x00".to_vec();
        b.extend("XboxGames\0".encode_utf16().flat_map(u16::to_le_bytes));
        assert_eq!(gaming_root(&b).as_deref(), Some("XboxGames"));
        assert_eq!(gaming_root(b"nope"), None);
    }
}
