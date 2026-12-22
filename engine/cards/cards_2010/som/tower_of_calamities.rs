// Generated from the card store by `just card header`: notes go below the end marker.
//! Tower of Calamities {4}
//! Artifact
//!
//! {8}, {T}: This artifact deals 12 damage to target creature.
// End of the generated card header.
// Phase draft bdb94b900959: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
