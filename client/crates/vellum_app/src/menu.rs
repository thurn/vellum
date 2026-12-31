//! Core policy for the installed modes offered when starting a game.

use std::collections::BTreeSet;
use std::sync::LazyLock;

use serde::Deserialize;
use vellum_client::app::{FormatPick, ModeMenu, mode_pick};
use vellum_module::ModuleId;
use vellum_module_registry_rules::{MODE_MODULES, MODES};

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
    fn read(source: &str, owners: &[(&str, &str)]) -> Result<Self, String> {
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
        // `main_menu` lists modes, and `core` and `switched_off` list modules.
        let owner = |id: &String| {
            (owners.iter())
                .find(|(mode, _)| mode == id)
                .map_or_else(|| id.clone(), |&(_, module)| module.to_owned())
        };
        if let Some(id) = (policy.core.iter().cloned())
            .chain(policy.main_menu.iter().map(owner))
            .find(|id| policy.switched_off.contains(id))
        {
            return Err(format!(
                "switched_off conflicts with core or main_menu for {id:?}"
            ));
        }
        Ok(policy)
    }

    /// `owners` pairs each installed mode id with its module's id.
    fn menu(&self, available: &[FormatPick], owners: &[(&str, &str)]) -> ModeMenu {
        let off: Vec<String> = (owners.iter())
            .filter(|(_, module)| self.switched_off.iter().any(|id| id == module))
            .map(|&(mode, _)| mode.to_owned())
            .chain(self.switched_off.iter().cloned())
            .collect();
        ModeMenu::new(available, &self.main_menu, &off)
    }
}

pub(super) fn installed() -> Result<&'static ModeMenu, &'static str> {
    static MENU: LazyLock<Result<ModeMenu, String>> = LazyLock::new(|| {
        let policy = Policy::read(POLICY, MODE_MODULES)
            .map_err(|error| format!("data/modules.json: {error}"))?;
        let available: Vec<_> = std::iter::once(FormatPick::CONSTRUCTED)
            .chain(MODES.iter().filter_map(mode_pick))
            .collect();
        Ok(policy.menu(&available, MODE_MODULES))
    });
    MENU.as_ref().map_err(String::as_str)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn built_in() -> [FormatPick; 3] {
        ModeMenu::built_in().primary[..].try_into().unwrap()
    }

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
            &[],
        )
        .unwrap();
        let [dandan, _, commander] = built_in();
        assert_eq!(
            policy.menu(&[dandan, commander], &[]).primary,
            [commander, dandan]
        );
        assert_eq!(policy.menu(&[dandan], &[]).primary, [dandan]);
    }

    #[test]
    fn module_menu_excludes_every_mode_of_a_switched_off_module() {
        let owners = [("commander", "commander"), ("dandan", "commander")];
        let policy = Policy::read(
            r#"{"legacy_built_in":[],"core":[],"main_menu":["dandan"],"on_by_default":[],"switched_off":["commander"]}"#,
            &[],
        )
        .unwrap();
        let [dandan, _, commander] = built_in();
        let available = [commander, dandan];
        assert!(policy.menu(&available, &[]).more.is_empty());
        assert_eq!(policy.menu(&available, &[]).primary, [dandan]);
        assert!(policy.menu(&available, &owners).primary.is_empty());
    }

    #[test]
    fn module_menu_rejects_conflicting_policy() {
        let error = Policy::read(
            r#"{"legacy_built_in":[],"core":["dandan"],"main_menu":[],"on_by_default":[],"switched_off":["dandan"]}"#,
            &[],
        )
        .err()
        .unwrap();
        assert!(error.contains("switched_off conflicts"));
    }
}
