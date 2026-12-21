use super::{has_files, installed_programs, reg_key, reg_str, Game, Launch};
use std::path::Path;
use winreg::enums::*;

pub fn installed() -> bool {
    reg_str(HKEY_LOCAL_MACHINE, r"SOFTWARE\Ubisoft\Launcher", "InstallDir").is_some_and(|d| has_files(Path::new(&d)))
}

pub fn games() -> Vec<Game> {
    let Some(list) = reg_key(HKEY_LOCAL_MACHINE, r"SOFTWARE\Ubisoft\Launcher\Installs") else { return vec![] };
    let programs = installed_programs();
    list.enum_keys()
        .flatten()
        .filter_map(|id| {
            let dir: String = list.open_subkey(&id).ok()?.get_value("InstallDir").ok()?;
            let dir = dir.replace('/', "\\");
            let path = Path::new(&dir);
            // Cloud saves alone can keep the folder alive, so look for the program too.
            let exe = super::guess_exe(path)?;
            let key = format!("Uplay Install {id}");
            let title = programs
                .iter()
                .find(|p| p.key.eq_ignore_ascii_case(&key))
                .map(|p| p.name.clone())
                .or_else(|| path.file_name().map(|n| n.to_string_lossy().into_owned()))?;
            Some(Game {
                id: format!("ubisoft:{id}"),
                title,
                source: "ubisoft".into(),
                exe: exe.to_string_lossy().into_owned(),
                launch: Launch::uri(format!("uplay://launch/{id}/0")),
                dir,
                ..Default::default()
            })
        })
        .collect()
}
