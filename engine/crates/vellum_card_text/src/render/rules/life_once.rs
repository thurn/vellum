//! Renders [`vellum_card::Governed::LifeForManaValueOnce`].

use super::super::Ctx;
use super::super::filters::Kind;
use super::super::words::list;
use crate::{Filter, Zone, ZoneSet};

impl Ctx {
    /// "Once during each of your turns, you may cast a spell from your hand by paying life equal
    /// to its mana value rather than paying its mana cost" (or without a zone phrase when
    /// `from == ZoneSet::ALL`).
    pub(super) fn life_for_mana_value_once(&mut self, spells: Filter, from: ZoneSet) -> String {
        let spell = self.noun(spells, Kind::Spell).indefinite(Kind::Spell);
        let from_words = if from == ZoneSet::ALL {
            String::new()
        } else {
            let places: Vec<String> = [
                (Zone::Hand, "your hand"),
                (Zone::Library, "the top of your library"),
                (Zone::Exile, "exile"),
                (Zone::Graveyard, "your graveyard"),
            ]
            .into_iter()
            .filter(|&(zone, _)| from.contains(zone))
            .map(|(_, words)| words.to_owned())
            .collect();
            format!(" from {}", list(&places, "or"))
        };
        format!(
            "once during each of your turns, you may cast {spell}{from_words} by paying life \
             equal to its mana value rather than paying its mana cost"
        )
    }
}
