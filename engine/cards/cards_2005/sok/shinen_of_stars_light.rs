// Generated from the card store by `just card header`: notes go below the end marker.
//! Shinen of Stars' Light {2}{W}
//! Creature — Spirit, 2/1
//!
//! First strike
//! Channel — {1}{W}, Discard this card: Target creature gains first strike until end of turn.
// End of the generated card header.
// Provisional (unread 335ba1ac7a5d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShinenOfStarsLight
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::channel(mana("{1}{W}"))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        ))])
    .card();
