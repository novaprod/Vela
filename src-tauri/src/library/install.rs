//! Installing a game the player owns but has not put on this PC. The store
//! keeps the work: Vela only opens it on the right game. What to open is
//! decided by a plain function, so the rule can be tried without Windows.

use super::Game;
use serde::Serialize;

/// What Vela will do once the player has confirmed.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Plan {
    /// Steam opens its own install dialog.
    Steam { target: String },
    /// The Epic Games Launcher opens on the game; the install finishes there.
    Epic { target: String },
    /// Nothing safe was found.
    None,
}

/// The link found when the game was listed, only when it is the kind Vela
/// expects, so nothing else can be opened through a game's own data.
pub fn plan(game: &Game) -> Plan {
    if game.installed {
        return Plan::None;
    }
    match (game.source.as_str(), game.install.as_str()) {
        ("steam", target) if target.starts_with("steam://install/") => Plan::Steam { target: target.into() },
        ("epic", target) if target.starts_with("com.epicgames.launcher://apps/") && target.contains("?action=install") => Plan::Epic { target: target.into() },
        _ => Plan::None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game(source: &str, install: &str, installed: bool) -> Game {
        Game { source: source.into(), install: install.into(), installed, ..Default::default() }
    }

    #[test]
    fn opens_the_store_on_the_game_and_nothing_else() {
        assert_eq!(plan(&game("steam", "steam://install/10", false)), Plan::Steam { target: "steam://install/10".into() });
        assert_eq!(
            plan(&game("epic", "com.epicgames.launcher://apps/ns%3Acid%3Aapp?action=install", false)),
            Plan::Epic { target: "com.epicgames.launcher://apps/ns%3Acid%3Aapp?action=install".into() }
        );
        // A game already on this PC, or a link Vela does not know, stays alone.
        assert_eq!(plan(&game("steam", "steam://install/10", true)), Plan::None);
        assert_eq!(plan(&game("steam", "steam://run/10", false)), Plan::None);
        assert_eq!(plan(&game("epic", "com.epicgames.launcher://apps/ns?action=launch", false)), Plan::None);
        assert_eq!(plan(&game("custom", "", false)), Plan::None);
    }
}
