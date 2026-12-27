// Generated from the card store by `just card header`: notes go below the end marker.
//! Hellspark Elemental {1}{R}
//! Creature — Elemental, 3/1
//!
//! Trample, haste
//! At the beginning of the end step, sacrifice this creature.
//! Unearth {1}{R} ({1}{R}: Return this card from your graveyard to the battlefield. It gains haste.
//! Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth
//! only as a sorcery.)
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HellsparkElemental
    .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .effect(&sacrifice(this())),
        Ability::unearth(mana("{1}{R}"), 2),
        Ability::unearth_exile(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
