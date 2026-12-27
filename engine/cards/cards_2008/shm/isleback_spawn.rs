// Generated from the card store by `just card header`: notes go below the end marker.
//! Isleback Spawn {5}{U}{U}
//! Creature — Kraken, 4/8
//!
//! Shroud (This creature can't be the target of spells or abilities.)
//! This creature gets +4/+8 as long as a library has twenty or fewer cards in it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The number of cards in your library", read for each player in their place.
const LIBRARY_SIZE: Amount = Amount::Count(&library_of(&Players::You));

pub static CARD: CardDef = Printed::IslebackSpawn
    .keywords(Keywords::SHROUD)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Fewest(Players::EachPlayer, &LIBRARY_SIZE),
            Comparison::AtMost,
            Amount::Fixed(20),
        )),
        modifications: &[Modification::ModifyPt(4, 8)],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
