// Generated from the card store by `just card header`: notes go below the end marker.
//! Viashino Bladescout {1}{R}{R}
//! Creature — Lizard Scout, 2/1
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! When this creature enters, target creature gains first strike until end of turn.
// End of the generated card header.
// Phase draft b70292798716: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViashinoBladescout
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        ))])
    .card();
