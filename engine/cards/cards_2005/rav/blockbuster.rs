// Generated from the card store by `just card header`: notes go below the end marker.
//! Blockbuster {3}{R}{R}
//! Enchantment
//!
//! {1}{R}, Sacrifice this enchantment: It deals 3 damage to each tapped creature and each player.
// End of the generated card header.
// Provisional (unread 9f0565f6833e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Blockbuster
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{R}"), &[CostPart::SACRIFICE])).effect(
            &Effect::DealDamage {
                to: Recipients::Both(
                    each_player(),
                    permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Tapped,
                    ])),
                ),
                amount: Amount::Fixed(3),
            },
        ),
    ])
    .card();
