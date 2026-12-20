// Generated from the card store by `just card header`: notes go below the end marker.
//! Aegis Automaton {2}
//! Artifact Creature — Construct, 0/3
//!
//! {4}{W}: Return another target creature you control to its owner's hand.
// End of the generated card header.
// Phase draft 21518daf2531: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AegisAutomaton
    .abilities(&[Ability::activated(Cost::mana(mana("{4}{W}")))
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )
            .other(),
        )
        .effect(&return_to_hand(target()))])
    .card();
