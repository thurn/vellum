// Generated from the card store by `just card header`: notes go below the end marker.
//! Festering Evil {3}{B}{B}
//! Enchantment
//!
//! At the beginning of your upkeep, this enchantment deals 1 damage to each creature and each
//! player.
//! {B}{B}, Sacrifice this enchantment: It deals 3 damage to each creature and each player.
// End of the generated card header.
// Provisional (unread 419d771f26c2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FesteringEvil
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(
            &Effect::DealDamage {
                to: Recipients::Both(each_player(), permanents(Filter::Types(Types::CREATURE))),
                amount: Amount::Fixed(1),
            },
        ),
        Ability::activated(Cost::of(mana("{B}{B}"), &[CostPart::SACRIFICE])).effect(
            &Effect::DealDamage {
                to: Recipients::Both(each_player(), permanents(Filter::Types(Types::CREATURE))),
                amount: Amount::Fixed(3),
            },
        ),
    ])
    .card();
