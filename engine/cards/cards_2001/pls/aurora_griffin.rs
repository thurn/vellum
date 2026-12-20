// Generated from the card store by `just card header`: notes go below the end marker.
//! Aurora Griffin {3}{W}
//! Creature — Griffin, 2/2
//!
//! Flying
//! {W}: Target permanent becomes white until end of turn.
// End of the generated card header.
// Phase draft 43c343841fe3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AuroraGriffin
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{W}")))
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&modify(
            target(),
            &[Modification::SetColors(Colors::WHITE)],
            Duration::EndOfTurn,
        ))])
    .card();
