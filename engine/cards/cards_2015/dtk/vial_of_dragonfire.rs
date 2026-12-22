// Generated from the card store by `just card header`: notes go below the end marker.
//! Vial of Dragonfire {2}
//! Artifact
//!
//! {2}, {T}, Sacrifice this artifact: It deals 2 damage to target creature.
// End of the generated card header.
// Phase draft e2e1e588ebf2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VialOfDragonfire
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(2),
            }),
    ])
    .card();
