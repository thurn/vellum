// Generated from the card store by `just card header`: notes go below the end marker.
//! Shinen of Fury's Fire {2}{R}
//! Creature — Spirit, 2/1
//!
//! Haste
//! Channel — {R}, Discard this card: Target creature gains haste until end of turn.
// End of the generated card header.
// Provisional (unread e1a6bd030fdd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShinenOfFurysFire
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::channel(mana("{R}"))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        ))])
    .card();
