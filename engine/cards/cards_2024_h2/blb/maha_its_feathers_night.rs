// Generated from the card store by `just card header`: notes go below the end marker.
//! Maha, Its Feathers Night {3}{B}{B}
//! Legendary Creature — Elemental Bird, 6/5
//!
//! Flying, trample
//! Ward—Discard a card.
//! Creatures your opponents control have base toughness 1.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ONE: Amount = Amount::Fixed(1);

pub static CARD: CardDef = Printed::MahaItsFeathersNight
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::ward(Cost::of_parts(&[CostPart::discard(Filter::Any)])),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                creature(),
                Filter::Whose(&Players::EachOpponent),
            ])),
            condition: None,
            modifications: &[Modification::SetBaseToughness(&ONE)],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
