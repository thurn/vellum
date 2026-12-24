// Generated from the card store by `just card header`: notes go below the end marker.
//! Ulcerate {B}
//! Instant
//!
//! Target creature gets -3/-3 until end of turn. You lose 3 life.
// End of the generated card header.
// Provisional (unread fa48f3a06b61, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Ulcerate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(-3, -3)],
                Duration::EndOfTurn,
            ),
            lose_life(you(), 3),
        ]))])
    .card();
