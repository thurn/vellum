// Generated from the card store by `just card header`: notes go below the end marker.
//! High-Flying Ace {2}{W}
//! Creature — Bird Mutant, 2/3
//!
//! Flying
//! {3}{W}: Target creature without flying gains flying until end of turn. Activate only as a
//! sorcery.
// End of the generated card header.
// Phase draft 4568ffe09078: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HighFlyingAce
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{W}")))
        .as_a_sorcery()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Keywords(Keywords::FLYING)),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))])
    .card();
