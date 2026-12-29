//! Core policy for the installed modes offered when starting a game.

use std::collections::BTreeSet;
use std::sync::LazyLock;

use serde::Deserialize;
use vellum_client::app::FormatPick;
use vellum_module::ModuleId;

const POLICY: &str = include_str!("../../../../data/modules.json");

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Policy {
    core: Vec<String>,
    main_menu: Vec<String>,
    on_by_default: Vec<String>,
    switched_off: Vec<String>,
}

impl Policy {
    fn read(source: &str) -> Result<Self, String> {
        let policy: Self = serde_json::from_str(source).map_err(|error| error.to_string())?;
        for (field, ids) in [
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

    fn eligible<'a>(
        &'a self,
        available: &'a [FormatPick],
    ) -> impl Iterator<Item = FormatPick> + 'a {
        available
            .iter()
            .copied()
            .filter(|mode| !self.switched_off.iter().any(|id| id == mode.id()))
    }

    fn main_menu(&self, available: &[FormatPick]) -> Vec<FormatPick> {
        let find = |id: &str| self.eligible(available).find(|mode| mode.id() == id);
        let mut menu: Vec<_> = self.main_menu.iter().filter_map(|id| find(id)).collect();
        // Keep Constructed in its shipped position after Dandân.
        if let Some(constructed) = find(FormatPick::CONSTRUCTED.id()) {
            let after_dandan = menu
                .iter()
                .position(|mode| *mode == FormatPick::DANDAN)
                .map_or(0, |index| index + 1);
            menu.insert(after_dandan, constructed);
        }
        menu
    }
}

pub(super) fn installed() -> Result<&'static [FormatPick], &'static str> {
    static MENU: LazyLock<Result<Vec<FormatPick>, String>> = LazyLock::new(|| {
        let policy = Policy::read(POLICY).map_err(|error| format!("data/modules.json: {error}"))?;
        // Each core mode supplies a built-in descriptor until its migration replaces it.
        Ok(policy.main_menu(FormatPick::built_in_menu()))
    });
    MENU.as_deref().map_err(String::as_str)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn module_menu_keeps_shipped_modes_with_an_empty_registry() {
        assert_eq!(
            installed().unwrap(),
            [
                FormatPick::DANDAN,
                FormatPick::CONSTRUCTED,
                FormatPick::COMMANDER
            ],
        );
    }

    #[test]
    fn module_menu_skips_unavailable_modes_and_preserves_promotion_order() {
        let policy = Policy::read(
            r#"{"core":[],"main_menu":["commander","missing","dandan"],"on_by_default":[],"switched_off":[]}"#,
        )
        .unwrap();
        let dandan = FormatPick::DANDAN;
        let commander = FormatPick::COMMANDER;
        assert_eq!(policy.main_menu(&[dandan, commander]), [commander, dandan]);
        assert_eq!(policy.main_menu(&[dandan]), [dandan]);
    }

    #[test]
    fn module_menu_excludes_switched_off_descriptors() {
        let policy = Policy::read(
            r#"{"core":[],"main_menu":["dandan"],"on_by_default":[],"switched_off":["commander"]}"#,
        )
        .unwrap();
        let available = [FormatPick::COMMANDER, FormatPick::DANDAN];
        assert_eq!(
            policy.eligible(&available).collect::<Vec<_>>(),
            [FormatPick::DANDAN]
        );
        assert_eq!(FormatPick::find("commander"), Some(FormatPick::COMMANDER));
    }

    #[test]
    fn module_menu_rejects_conflicting_policy() {
        let error = Policy::read(
            r#"{"core":["dandan"],"main_menu":[],"on_by_default":[],"switched_off":["dandan"]}"#,
        )
        .err()
        .unwrap();
        assert!(error.contains("switched_off conflicts"));
    }
}
