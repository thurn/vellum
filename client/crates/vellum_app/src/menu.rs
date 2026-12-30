//! Core policy for the installed modes offered when starting a game.

use std::collections::BTreeSet;
use std::sync::LazyLock;

use serde::Deserialize;
use vellum_client::app::{FormatPick, ModeMenu};
use vellum_module::ModuleId;
use vellum_module_registry_rules::MODES;

const POLICY: &str = include_str!("../../../../data/modules.json");

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Policy {
    legacy_built_in: Vec<String>,
    core: Vec<String>,
    main_menu: Vec<String>,
    on_by_default: Vec<String>,
    switched_off: Vec<String>,
}

impl Policy {
    fn read(source: &str) -> Result<Self, String> {
        let policy: Self = serde_json::from_str(source).map_err(|error| error.to_string())?;
        for (field, ids) in [
            ("legacy_built_in", &policy.legacy_built_in),
            ("core", &policy.core),
            ("main_menu", &policy.main_menu),
            ("on_by_default", &policy.on_by_default),
            ("switched_off", &policy.switched_off),
        ] {
            let mut seen = BTreeSet::new();
            for id in ids {
                if ModuleId::parse(id).is_err() {
                    return Err(format!("{field}: invalid or reserved module ID {id:?}"));
                }
                if !seen.insert(id) {
                    return Err(format!("{field}: duplicate module ID {id:?}"));
                }
            }
        }
        if !policy.on_by_default.is_empty() {
            return Err("on_by_default requires background module support".to_owned());
        }
        if let Some(id) = policy
            .core
            .iter()
            .chain(&policy.main_menu)
            .find(|id| policy.switched_off.contains(id))
        {
            return Err(format!(
                "switched_off conflicts with core or main_menu for {id:?}"
            ));
        }
        Ok(policy)
    }

    fn menu(&self, available: &[FormatPick]) -> ModeMenu {
        ModeMenu::new(available, &self.main_menu, &self.switched_off)
    }
}

pub(super) fn installed() -> Result<&'static ModeMenu, &'static str> {
    static MENU: LazyLock<Result<ModeMenu, String>> = LazyLock::new(|| {
        let policy = Policy::read(POLICY).map_err(|error| format!("data/modules.json: {error}"))?;
        let mut available = vec![FormatPick::CONSTRUCTED];
        available.extend(
            policy
                .legacy_built_in
                .iter()
                .filter_map(|id| FormatPick::find(id)),
        );
        if let Some(deck) = MODES
            .iter()
            .find(|mode| mode.id.as_str() == FormatPick::DANDAN.id())
            .and_then(|mode| mode.decks.first())
        {
            available.push(FormatPick::dandan(deck.key));
        }
        if let Some(commander) = commander() {
            available.push(commander);
        }
        Ok(policy.menu(&available))
    });
    MENU.as_ref().map_err(String::as_str)
}

fn commander() -> Option<FormatPick> {
    static DECKS: LazyLock<Vec<&'static str>> = LazyLock::new(|| {
        MODES
            .iter()
            .find(|mode| mode.id.as_str() == FormatPick::COMMANDER.id())
            .into_iter()
            .flat_map(|mode| mode.decks.iter().map(|deck| deck.key))
            .collect()
    });
    let mode = MODES
        .iter()
        .find(|mode| mode.id.as_str() == FormatPick::COMMANDER.id())?;
    (!DECKS.is_empty()).then(|| FormatPick::commander(&DECKS, mode.format.seats().max))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn module_menu_keeps_shipped_modes_in_order() {
        assert!(installed().unwrap().more.is_empty());
        assert_eq!(
            installed()
                .unwrap()
                .primary
                .iter()
                .map(|mode| mode.id())
                .collect::<Vec<_>>(),
            ["dandan", "constructed", "commander"],
        );
    }

    #[test]
    fn module_menu_skips_unavailable_modes_and_preserves_promotion_order() {
        let policy = Policy::read(
            r#"{"legacy_built_in":[],"core":[],"main_menu":["commander","missing","dandan"],"on_by_default":[],"switched_off":[]}"#,
        )
        .unwrap();
        let dandan = FormatPick::DANDAN;
        let commander = FormatPick::COMMANDER;
        assert_eq!(
            policy.menu(&[dandan, commander]).primary,
            [commander, dandan]
        );
        assert_eq!(policy.menu(&[dandan]).primary, [dandan]);
    }

    #[test]
    fn module_menu_excludes_switched_off_descriptors() {
        let policy = Policy::read(
            r#"{"legacy_built_in":[],"core":[],"main_menu":["dandan"],"on_by_default":[],"switched_off":["commander"]}"#,
        )
        .unwrap();
        let available = [FormatPick::COMMANDER, FormatPick::DANDAN];
        assert!(policy.menu(&available).more.is_empty());
        assert_eq!(policy.menu(&available).primary, [FormatPick::DANDAN]);
        assert_eq!(FormatPick::find("commander"), Some(FormatPick::COMMANDER));
    }

    #[test]
    fn module_menu_rejects_conflicting_policy() {
        let error = Policy::read(
            r#"{"legacy_built_in":[],"core":["dandan"],"main_menu":[],"on_by_default":[],"switched_off":["dandan"]}"#,
        )
        .err()
        .unwrap();
        assert!(error.contains("switched_off conflicts"));
    }
}
