// Generated from the card store by `just card header`: notes go below the end marker.
//! Thrashing Mudspawn {3}{B}{B}
//! Creature — Beast, 4/4
//!
//! Whenever this creature is dealt damage, you lose that much life.
//! Morph {1}{B}{B} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Phase draft cf7a76c0d32d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThrashingMudspawn
    .abilities(&[
        Ability::triggered(&Trigger::IS_DEALT_DAMAGE).effect(&Effect::LoseLife {
            player: you(),
            amount: Amount::Carried,
        }),
    ])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{1}{B}{B}")))])
    .card();
