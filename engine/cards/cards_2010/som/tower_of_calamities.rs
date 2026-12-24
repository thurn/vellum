// Generated from the card store by `just card header`: notes go below the end marker.
//! Tower of Calamities {4}
//! Artifact
//!
//! {8}, {T}: This artifact deals 12 damage to target creature.
// End of the generated card header.
// Provisional (unread bdb94b900959, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TowerOfCalamities
    .abilities(
        &[Ability::activated(Cost::of(mana("{8}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(12),
            })],
    )
    .card();
