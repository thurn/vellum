// Generated from the card store by `just card header`: notes go below the end marker.
//! Faith Healer {1}{W}
//! Creature — Human Cleric, 1/1
//!
//! Sacrifice an enchantment: You gain life equal to the sacrificed enchantment's mana value.
// End of the generated card header.
// Provisional (unread f2559cbd99fa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FaithHealer
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::ENCHANTMENT,
        ))]))
        .effect(&Effect::GainLife {
            player: you(),
            amount: Amount::ManaValue(Objects::Paid(CostAction::Sacrifice)),
        }),
    ])
    .card();
