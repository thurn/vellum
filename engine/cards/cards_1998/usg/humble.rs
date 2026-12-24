// Generated from the card store by `just card header`: notes go below the end marker.
//! Humble {1}{W}
//! Instant
//!
//! Until end of turn, target creature loses all abilities and has base power and toughness 0/1.
// End of the generated card header.
// Phase draft 0f796d12c4fc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Humble
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::LoseAllAbilities,
                Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(1)),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
