// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloudheath Drake {4}{U}
//! Artifact Creature — Drake, 3/3
//!
//! Flying
//! {1}{W}: This creature gains vigilance until end of turn.
// End of the generated card header.
// Phase draft 714d6b0dd8f5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
