// Generated from the card store by `just card header`: notes go below the end marker.
//! Fodder Cannon {4}
//! Artifact
//!
//! {4}, {T}, Sacrifice a creature: This artifact deals 4 damage to target creature.
// End of the generated card header.
// Provisional (unread 4faad5ee20d9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FodderCannon
    .abilities(&[Ability::activated(Cost::of(
        mana("{4}"),
        &[
            CostPart::TAP,
            CostPart::sacrifice(Filter::Types(Types::CREATURE)),
        ],
    ))
    .target(&TargetSpec::creature())
    .effect(&Effect::DealDamage {
        to: Recipients::Permanents(target()),
        amount: Amount::Fixed(4),
    })])
    .card();
