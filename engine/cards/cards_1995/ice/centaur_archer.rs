// Generated from the card store by `just card header`: notes go below the end marker.
//! Centaur Archer {1}{R}{G}
//! Creature — Centaur Archer, 3/2
//!
//! {T}: This creature deals 1 damage to target creature with flying.
// End of the generated card header.
// Phase draft 5197952f78e2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CentaurArcher
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(1),
        })])
    .card();
