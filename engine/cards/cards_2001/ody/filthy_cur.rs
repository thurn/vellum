// Generated from the card store by `just card header`: notes go below the end marker.
//! Filthy Cur {1}{B}
//! Creature — Dog, 2/2
//!
//! Whenever this creature is dealt damage, you lose that much life.
// End of the generated card header.
// Phase draft 6cb08de932d8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FilthyCur
    .abilities(&[
        Ability::triggered(&Trigger::IS_DEALT_DAMAGE).effect(&Effect::LoseLife {
            player: you(),
            amount: Amount::Carried,
        }),
    ])
    .card();
