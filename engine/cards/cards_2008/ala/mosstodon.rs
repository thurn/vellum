// Generated from the card store by `just card header`: notes go below the end marker.
//! Mosstodon {4}{G}
//! Creature — Plant Elephant, 5/3
//!
//! {1}: Target creature with power 5 or greater gains trample until end of turn.
// End of the generated card header.
// Phase draft ed1c4455fd5c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Mosstodon
    .abilities(&[Ability::activated(Cost::mana(mana("{1}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), power_at_least(5)]),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::TRAMPLE)],
            Duration::EndOfTurn,
        ))])
    .card();
