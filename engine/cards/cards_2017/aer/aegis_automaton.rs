// Generated from the card store by `just card header`: notes go below the end marker.
//! Aegis Automaton {2}
//! Artifact Creature — Construct, 0/3
//!
//! {4}{W}: Return another target creature you control to its owner's hand.
// End of the generated card header.
// Provisional (unread 21518daf2531, rulings, ui): `just set debt` says what is left to settle.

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
