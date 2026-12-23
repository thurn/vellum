// Generated from the card store by `just card header`: notes go below the end marker.
//! The Wasp, Janet Van Dyne {2}{W}
//! Legendary Creature — Human Hero, 1/1
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! When The Wasp enters, she deals 4 damage to target tapped creature an opponent controls.
// End of the generated card header.
// Phase draft 509cd6d19d48: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheWaspJanetVanDyne
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
                Filter::Tapped,
            ]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(4),
        })])
    .card();
