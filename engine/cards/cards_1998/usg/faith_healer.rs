// Generated from the card store by `just card header`: notes go below the end marker.
//! Faith Healer {1}{W}
//! Creature — Human Cleric, 1/1
//!
//! Sacrifice an enchantment: You gain life equal to the sacrificed enchantment's mana value.
// End of the generated card header.
// Phase draft f2559cbd99fa: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
