// Generated from the card store by `just card header`: notes go below the end marker.
//! Corpse Harvester {3}{B}{B}
//! Creature — Zombie Wizard, 3/3
//!
//! {1}{B}, {T}, Sacrifice a creature: Search your library for a Zombie card and a Swamp card,
//! reveal them, put them into your hand, then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CorpseHarvester
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{B}"),
        &[
            CostPart::TAP,
            CostPart::sacrifice(Filter::Types(Types::CREATURE)),
        ],
    ))
    .effect(&Effect::Search {
        player: Players::You,
        filter: Filter::AnyOf(&[
            Filter::Subtype(Subtype::Zombie),
            Filter::Subtype(Subtype::Swamp),
        ]),
        count: Amount::Fixed(2),
        found: Found::RevealOneOfEachToHand,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
