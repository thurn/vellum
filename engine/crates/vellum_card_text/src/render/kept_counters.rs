//! Template for counters that stay on an object as it changes zones
//! ([`crate::Ability::retain_counters_except`]).

use super::Ctx;
use crate::ability::Ability;
use crate::ids::{Zone, ZoneSet};

impl Ctx {
    /// "Counters remain on Me as it moves to any zone other than a player's hand or library."
    pub(super) fn kept_counters(&self, ability: &Ability) -> Option<String> {
        let except = ability.loses_counters_in()?;
        let this = &self.this;
        let places: Vec<&str> = [
            (Zone::Hand, "hand"),
            (Zone::Library, "library"),
            (Zone::Graveyard, "graveyard"),
        ]
        .into_iter()
        .filter_map(|(zone, name)| except.contains(zone).then_some(name))
        .collect();
        let except = if except == ZoneSet::NONE {
            String::new()
        } else {
            format!(" other than a player's {}", places.join(" or "))
        };
        Some(format!(
            "Counters remain on {this} as it moves to any zone{except}."
        ))
    }
}
