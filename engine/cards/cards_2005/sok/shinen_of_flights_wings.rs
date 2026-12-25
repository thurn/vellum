// Generated from the card store by `just card header`: notes go below the end marker.
//! Shinen of Flight's Wings {4}{U}
//! Creature — Spirit, 3/3
//!
//! Flying
//! Channel — {U}, Discard this card: Target creature gains flying until end of turn.
// End of the generated card header.
// Provisional (unread 31b543dbfe10, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShinenOfFlightsWings
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::channel(mana("{U}"))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))])
    .card();
