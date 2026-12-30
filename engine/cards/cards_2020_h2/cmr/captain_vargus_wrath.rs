// Generated from the card store by `just card header`: notes go below the end marker.
//! Captain Vargus Wrath {U}{R}
//! Legendary Creature — Orc Pirate, 1/1
//!
//! Whenever Captain Vargus Wrath attacks, Pirates you control get +1/+1 until end of turn for each
//! time you've cast a commander from the command zone this game.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Pirates you control".
const YOUR_PIRATES: Objects = permanents(Filter::All(&[
    Filter::Subtype(Subtype::Pirate),
    Filter::Whose(&Players::You),
]));

/// "For each time you've cast a commander from the command zone this game".
const CASTS: Amount = Amount::Times(1, &Amount::CommanderCasts(Players::You));

pub static CARD: CardDef = Printed::CaptainVargusWrath
    .abilities(&[Ability::triggered(&Trigger::ATTACKS).effect(&modify(
        YOUR_PIRATES,
        &[Modification::plus_pt_by(&CASTS, &CASTS)],
        Duration::EndOfTurn,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
