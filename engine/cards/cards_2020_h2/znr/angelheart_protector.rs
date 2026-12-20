// Generated from the card store by `just card header`: notes go below the end marker.
//! Angelheart Protector {2}{W}
//! Creature — Human Cleric, 3/2
//!
//! When this creature enters, target creature you control gains indestructible until end of turn.
//! (Damage and effects that say "destroy" don't destroy it.)
// End of the generated card header.
// Phase draft 7ab95a22249b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngelheartProtector
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        ))])
    .card();
