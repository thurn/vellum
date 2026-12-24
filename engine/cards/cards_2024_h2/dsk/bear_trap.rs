// Generated from the card store by `just card header`: notes go below the end marker.
//! Bear Trap {1}
//! Artifact
//!
//! Flash
//! {3}, {T}, Sacrifice this artifact: It deals 3 damage to target creature.
// End of the generated card header.
// Provisional (unread c4957bfb55fe, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BearTrap
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            }),
    ])
    .card();
