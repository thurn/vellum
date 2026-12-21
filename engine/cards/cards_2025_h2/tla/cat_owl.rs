// Generated from the card store by `just card header`: notes go below the end marker.
//! Cat-Owl {3}{W/U}
//! Creature — Cat Bird, 3/3
//!
//! Flying
//! Whenever this creature attacks, untap target artifact or creature.
// End of the generated card header.
// Phase draft a6ae107a30ab: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CatOwl
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]),
        ))
        .effect(&Effect::Untap(target()))])
    .card();
