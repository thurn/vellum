// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcbound Reclaimer {4}
//! Artifact Creature — Golem, 0/0
//!
//! Remove a +1/+1 counter from this creature: Put target artifact card from your graveyard on top
//! of your library.
//! Modular 2 (This creature enters with two +1/+1 counters on it. When it dies, you may put its
//! +1/+1 counters on target artifact creature.)
// End of the generated card header.
// Phase draft 12bca04ecac0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcboundReclaimer
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::remove(CounterKind::PlusOne)]))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
            ))
            .effect(&put_into_library(target(), LibraryPosition::Top)),
        Ability::modular(2),
        Ability::modular_dies(),
    ])
    .card();
