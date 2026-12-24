// Generated from the card store by `just card header`: notes go below the end marker.
//! Lost in a Labyrinth {U}
//! Instant
//!
//! Target creature gets -3/-0 until end of turn. Scry 1. (Look at the top card of your library. You
//! may put that card on the bottom.)
// End of the generated card header.
// Provisional (unread 8b14ebbf18b2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LostInALabyrinth
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(-3, 0)],
                Duration::EndOfTurn,
            ),
            scry(you(), 1),
        ]))])
    .card();
