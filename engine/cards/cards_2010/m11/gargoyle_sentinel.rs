// Generated from the card store by `just card header`: notes go below the end marker.
//! Gargoyle Sentinel {3}
//! Artifact Creature — Gargoyle, 3/3
//!
//! Defender (This creature can't attack.)
//! {3}: Until end of turn, this creature loses defender and gains flying.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GargoyleSentinel
    .keywords(Keywords::DEFENDER)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{3}"))).effect(&modify(
            this(),
            &[
                Modification::LoseKeywords(Keywords::DEFENDER),
                Modification::AddKeywords(Keywords::FLYING),
            ],
            Duration::EndOfTurn,
        ))],
    )
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
