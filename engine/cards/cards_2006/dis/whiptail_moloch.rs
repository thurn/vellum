// Generated from the card store by `just card header`: notes go below the end marker.
//! Whiptail Moloch {4}{R}
//! Creature — Lizard, 6/3
//!
//! When this creature enters, it deals 3 damage to target creature you control.
// End of the generated card header.
// Phase draft 9ff2a7da5ba4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhiptailMoloch
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(3),
        })])
    .card();
