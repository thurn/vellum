// Generated from the card store by `just card header`: notes go below the end marker.
//! Pardic Lancer {4}{R}
//! Creature — Human Barbarian, 3/2
//!
//! Discard a card at random: This creature gets +1/+0 and gains first strike until end of turn.
// End of the generated card header.
// Provisional (no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PardicLancer
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard_at_random(1)])).effect(&modify(
            this(),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
