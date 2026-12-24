// Generated from the card store by `just card header`: notes go below the end marker.
//! Magma Vein {2}{R}
//! Enchantment
//!
//! {R}, Sacrifice a land: This enchantment deals 1 damage to each creature without flying.
// End of the generated card header.
// Provisional (unread 8ece44b827d9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MagmaVein
    .abilities(&[Ability::activated(Cost::of(
        mana("{R}"),
        &[CostPart::sacrifice(Filter::Types(Types::LAND))],
    ))
    .effect(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Keywords(Keywords::FLYING)),
        ]))),
        amount: Amount::Fixed(1),
    })])
    .card();
