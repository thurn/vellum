//! Returning every card of a kind from your graveyard: "return all land cards from your
//! graveyard to the battlefield tapped".

use super::super::Ctx;
use super::super::filters::Kind;
use super::super::words::capitalized;
use crate::continuous::Modification;
use crate::effect::{Objects, Players, PutOnto};
use crate::filter::Filter;

impl Ctx {
    /// "Return each creature card from your graveyard to the battlefield with a finality
    /// counter on it. Those creatures are Vampires in addition to their other types."
    pub(super) fn return_each_from_your_graveyard(
        &mut self,
        onto: &PutOnto,
        tapped: &str,
    ) -> Option<String> {
        let Objects::InZoneOf {
            zone: crate::Zone::Graveyard,
            players: Players::You,
            filter,
        } = onto.objects
        else {
            return None;
        };
        if onto.under.is_some() || onto.attacking.is_some() {
            return None;
        }
        // "Return all land cards from your graveyard to the battlefield tapped".
        if onto.changed.is_empty() {
            if !onto.counters.is_empty() {
                return None;
            }
            let kind = Kind::Card(None);
            let cards = self.noun(filter, kind).plural(kind);
            self.plural = true;
            return Some(format!(
                "return all {cards} from your graveyard to the battlefield{tapped}"
            ));
        }
        let Filter::Types(types) = filter else {
            return None;
        };
        if types != crate::Types::CREATURE
            || !matches!(onto.changed, [Modification::AddSubtypeWord(_)])
        {
            return None;
        }
        let counters = self.with_counters(onto, false);
        let changed = self.changed_as_entering(onto.changed, true)?;
        let changed = changed.replacen("they're ", "those creatures are ", 1);
        self.plural = true;
        Some(format!(
            "return each creature card from your graveyard to the battlefield{tapped}{counters}. \
             {}",
            capitalized(&changed)
        ))
    }
}
