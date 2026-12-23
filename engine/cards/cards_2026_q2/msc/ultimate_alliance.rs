// Generated from the card store by `just card header`: notes go below the end marker.
//! Ultimate Alliance {W}
//! Instant
//!
//! Ultimate Alliance deals damage equal to the number of creatures you control to target creature.
// End of the generated card header.
// Phase draft 1fb300100283: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UltimateAlliance
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
        })])
    .card();
