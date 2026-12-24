// Generated from the card store by `just card header`: notes go below the end marker.
//! Grapeshot Catapult {4}
//! Artifact Creature — Construct, 2/3
//!
//! {T}: This creature deals 1 damage to target creature with flying.
// End of the generated card header.
// Provisional (unread 494a65d5b633, rulings, ui): `just set debt` says what is left to settle.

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
