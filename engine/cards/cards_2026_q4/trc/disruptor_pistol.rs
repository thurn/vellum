// Generated from the card store by `just card header`: notes go below the end marker.
//! Disruptor Pistol {2}
//! Artifact
//!
//! {4}, {T}, Sacrifice this artifact: It deals 5 damage to target creature.
// End of the generated card header.
// Provisional (unread 06cefe053392, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DisruptorPistol
    .abilities(&[
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(5),
            }),
    ])
    .card();
