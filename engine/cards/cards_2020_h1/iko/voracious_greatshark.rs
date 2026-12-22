// Generated from the card store by `just card header`: notes go below the end marker.
//! Voracious Greatshark {3}{U}{U}
//! Creature — Shark, 5/4
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! When this creature enters, counter target artifact or creature spell.
// End of the generated card header.
// Phase draft fe18a519043d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoraciousGreatshark
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]),
        ))
        .effect(&counter(target()))])
    .card();
