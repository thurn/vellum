// Generated from the card store by `just card header`: notes go below the end marker.
//! Air Marshal {1}{U}
//! Creature — Human Soldier, 2/1
//!
//! {3}: Target Soldier gains flying until end of turn.
// End of the generated card header.
// Phase draft d284946f48a2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AirMarshal
    .abilities(&[Ability::activated(Cost::mana(mana("{3}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Subtype(Subtype::Soldier),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))])
    .card();
