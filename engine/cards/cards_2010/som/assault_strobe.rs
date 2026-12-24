// Generated from the card store by `just card header`: notes go below the end marker.
//! Assault Strobe {R}
//! Sorcery
//!
//! Target creature gains double strike until end of turn. (It deals both first-strike and regular
//! combat damage.)
// End of the generated card header.
// Provisional (unread 80d9d150cba1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AssaultStrobe
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
            Duration::EndOfTurn,
        ))])
    .card();
