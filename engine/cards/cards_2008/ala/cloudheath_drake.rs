// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloudheath Drake {4}{U}
//! Artifact Creature — Drake, 3/3
//!
//! Flying
//! {1}{W}: This creature gains vigilance until end of turn.
// End of the generated card header.
// Provisional (unread 714d6b0dd8f5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CloudheathDrake
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{W}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::VIGILANCE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
