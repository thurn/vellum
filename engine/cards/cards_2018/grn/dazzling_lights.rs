// Generated from the card store by `just card header`: notes go below the end marker.
//! Dazzling Lights {U}
//! Instant
//!
//! Target creature gets -3/-0 until end of turn.
//! Surveil 2. (Look at the top two cards of your library, then put any number of them into your
//! graveyard and the rest on top of your library in any order.)
// End of the generated card header.
// Provisional (unread 378ba22082a2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DazzlingLights
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(-3, 0)],
                Duration::EndOfTurn,
            ),
            surveil(you(), 2),
        ]))])
    .card();
