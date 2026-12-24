// Generated from the card store by `just card header`: notes go below the end marker.
//! Jump {U}
//! Instant
//!
//! Target creature gains flying until end of turn.
// End of the generated card header.
// Provisional (unread f4424866b58b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Jump
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))])
    .card();
