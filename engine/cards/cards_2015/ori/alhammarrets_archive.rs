// Generated from the card store by `just card header`: notes go below the end marker.
//! Alhammarret's Archive {5}
//! Legendary Artifact
//!
//! If you would gain life, you gain twice that much life instead.
//! If you would draw a card except the first one you draw in each of your draw steps, draw two
//! cards instead.
// End of the generated card header.
// Provisional (unread cf03cc50f5b4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlhammarretsArchive
    .abilities(&[
        Ability::replacing(&Replacement::multiplies_life_gained(Players::You, 2)),
        Ability::replacing(&Replacement::draws_except_first_in_draw_step(Players::You))
            .effect(&draw(you(), 2)),
    ])
    .card();
