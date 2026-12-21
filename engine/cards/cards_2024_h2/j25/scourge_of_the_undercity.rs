// Generated from the card store by `just card header`: notes go below the end marker.
//! Scourge of the Undercity {1}{B}
//! Creature — Gorgon Vampire, 2/1
//!
//! Lifelink (Damage dealt by this creature also causes you to gain that much life.)
//! When this creature enters, another target creature you control gains lifelink until end of turn.
// End of the generated card header.
// Phase draft c18551de38ad: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScourgeOfTheUndercity
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )
            .other(),
        )
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::LIFELINK)],
            Duration::EndOfTurn,
        ))])
    .card();
