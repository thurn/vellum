// Generated from the card store by `just card header`: notes go below the end marker.
//! Mine Raider {2}{R}
//! Creature — Human Rogue, 3/2
//!
//! Trample
//! When this creature enters, if you control another outlaw, create a Treasure token. (Assassins,
//! Mercenaries, Pirates, Rogues, and Warlocks are outlaws. A Treasure token is an artifact with
//! "{T}, Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

/// "You control another outlaw".
const ANOTHER_OUTLAW: Condition = Condition::Compare(
    Amount::Count(&Objects::Other(&permanents(Filter::All(&[
        Filter::OUTLAW,
        yours(),
    ])))),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::MineRaider
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&ANOTHER_OUTLAW)
        .effect(&create_tokens(you(), &TREASURE, 1))])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
