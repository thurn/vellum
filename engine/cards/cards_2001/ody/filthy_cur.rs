// Generated from the card store by `just card header`: notes go below the end marker.
//! Filthy Cur {1}{B}
//! Creature — Dog, 2/2
//!
//! Whenever this creature is dealt damage, you lose that much life.
// End of the generated card header.
// Provisional (unread 6cb08de932d8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FilthyCur
    .abilities(&[
        Ability::triggered(&Trigger::IS_DEALT_DAMAGE).effect(&Effect::LoseLife {
            player: you(),
            amount: Amount::Carried,
        }),
    ])
    .card();
