// Generated from the card store by `just card header`: notes go below the end marker.
//! Shriek of Dread {1}{B}
//! Instant
//!
//! Target creature gains fear until end of turn. (It can't be blocked except by artifact creatures
//! and/or black creatures.)
// End of the generated card header.
// Provisional (unread d23d883e857a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShriekOfDread
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::FEAR)],
            Duration::EndOfTurn,
        ))])
    .card();
