// Generated from the card store by `just card header`: notes go below the end marker.
//! Deepmuck Desperado {2}{U}
//! Creature — Homarid Mercenary, 2/4
//!
//! Whenever you commit a crime, each opponent mills three cards. This ability triggers only once
//! each turn. (Targeting opponents, anything they control, and/or cards in their graveyards is a
//! crime.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeepmuckDesperado
    .abilities(&[Ability::triggered(&Trigger::YOU_COMMIT_A_CRIME)
        .triggers_once_each_turn()
        .effect(&mill(each_opponent(), 3))])
    .card();
