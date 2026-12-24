// Generated from the card store by `just card header`: notes go below the end marker.
//! Frostling {R}
//! Creature — Spirit, 1/1
//!
//! Sacrifice this creature: It deals 1 damage to target creature.
// End of the generated card header.
// Provisional (unread 4581ee0e2476, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Frostling
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(1),
        })])
    .card();
