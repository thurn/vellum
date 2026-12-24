// Generated from the card store by `just card header`: notes go below the end marker.
//! Collective Nightmare {2}{B}
//! Instant
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! Target creature gets -3/-3 until end of turn.
// End of the generated card header.
// Provisional (unread dfb94d7c9132, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CollectiveNightmare
    .keywords(Keywords::CONVOKE)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-3, -3)],
            Duration::EndOfTurn,
        ))])
    .card();
