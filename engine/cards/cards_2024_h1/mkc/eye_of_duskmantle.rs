// Generated from the card store by `just card header`: notes go below the end marker.
//! Eye of Duskmantle {5}{B}{B}
//! Creature — Eye, 3/8
//!
//! Flying, lifelink
//! You may play lands and cast spells from among cards in your graveyard you've surveilled this
//! turn. If you cast a spell this way, you pay life equal to its mana value rather than paying its
//! mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EyeOfDuskmantle
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlayMatchingLandsFrom {
                zone: Zone::Graveyard,
                lands: Filter::GraveArrival(GraveArrival::Surveilled),
            },
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromGraveyardForLife(Filter::GraveArrival(
                GraveArrival::Surveilled,
            )),
            when: When::AsUsual,
        })
        .in_paragraph_before(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
