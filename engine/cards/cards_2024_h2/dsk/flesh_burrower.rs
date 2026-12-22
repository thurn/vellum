// Generated from the card store by `just card header`: notes go below the end marker.
//! Flesh Burrower {1}{G}
//! Creature — Insect, 2/2
//!
//! Deathtouch
//! Whenever this creature attacks, another target creature you control gains deathtouch until end
//! of turn.
// End of the generated card header.
// Phase draft b98c198ba9e2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FleshBurrower
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )
            .other(),
        )
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
            Duration::EndOfTurn,
        ))])
    .card();
