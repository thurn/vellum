// Generated from the card store by `just card header`: notes go below the end marker.
//! Grapeshot Catapult {4}
//! Artifact Creature — Construct, 2/3
//!
//! {T}: This creature deals 1 damage to target creature with flying.
// End of the generated card header.
// Phase draft 494a65d5b633: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrapeshotCatapult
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
