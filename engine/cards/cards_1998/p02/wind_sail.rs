// Generated from the card store by `just card header`: notes go below the end marker.
//! Wind Sail {1}{U}
//! Sorcery
//!
//! One or two target creatures gain flying until end of turn.
// End of the generated card header.
// Provisional (unread b0e0bda38d88, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WindSail
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature().range(1, 2))
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))])
    .card();
