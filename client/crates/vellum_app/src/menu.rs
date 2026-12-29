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

