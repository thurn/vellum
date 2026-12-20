// Generated from the card store by `just card header`: notes go below the end marker.
//! Keen Glidemaster {1}{U}
//! Creature — Human Soldier, 2/1
//!
//! {2}{U}: Target creature gains flying until end of turn.
// End of the generated card header.
// Phase draft 7558662ddcec: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KeenGlidemaster
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{U}")))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))])
    .card();
