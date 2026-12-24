// Generated from the card store by `just card header`: notes go below the end marker.
//! Prescient Chimera {3}{U}{U}
//! Creature — Chimera, 3/4
//!
//! Flying
//! Whenever you cast an instant or sorcery spell, scry 1. (Look at the top card of your library.
//! You may put that card on the bottom.)
// End of the generated card header.
// Provisional (unread 6fb41b4fd537, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrescientChimera
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()))
            .effect(&scry(you(), 1)),
    ])
    .card();
