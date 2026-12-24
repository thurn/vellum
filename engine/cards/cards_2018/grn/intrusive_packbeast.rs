// Generated from the card store by `just card header`: notes go below the end marker.
//! Intrusive Packbeast {4}{W}
//! Creature — Beast, 3/3
//!
//! Vigilance
//! When this creature enters, tap up to two target creatures your opponents control.
// End of the generated card header.
// Phase draft c2e1d35ead27: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IntrusivePackbeast
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&Effect::Tap(target()))])
    .card();
