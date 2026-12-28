//! The words for where a spell is cast from, in a change to what it costs.

use super::super::Ctx;
use crate::effect::Players;
use crate::filter::Filter;

impl Ctx {
    /// Where the caster casts the spells `spells` accepts from, after "you cast": "from exile",
    /// "from your graveyard or from exile", "from graveyards", or nothing where it asks for no
    /// zone ([`Filter::for_each_cast_zone`]).
    pub(in crate::render) fn cast_from(&mut self, spells: Filter, players: Players) -> String {
        let parts = match spells {
            Filter::All(parts) => parts,
            _ => std::slice::from_ref(&spells),
        };
        if parts.iter().any(Filter::is_cast_from_outside_hand) {
            let whose = self.possessive(players);
            return format!("from anywhere other than {whose} hand");
        }
        let mut zones = Vec::new();
        spells.for_each_cast_zone(&mut |zone, anyones| zones.push((zone, anyones)));
        let zones: Vec<String> = (zones.into_iter())
            .map(|(zone, anyones)| {
                let name = super::super::filters::zone_name(zone);
                if zone == crate::Zone::Exile {
                    "from exile".to_owned()
                } else if anyones {
                    format!("from {}", super::super::words::plural(name))
                } else {
                    format!("from {} {name}", self.possessive(players))
                }
            })
            .collect();
        zones.join(" or ")
    }
}
