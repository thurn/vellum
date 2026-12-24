// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodfire Colossus {6}{R}{R}
//! Creature — Giant, 6/6
//!
//! {R}, Sacrifice this creature: It deals 6 damage to each creature and each player.
// End of the generated card header.
// Provisional (unread 2e4595a1e152, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodfireColossus
    .abilities(&[
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::SACRIFICE])).effect(
            &Effect::DealDamage {
                to: Recipients::Both(each_player(), permanents(Filter::Types(Types::CREATURE))),
                amount: Amount::Fixed(6),
            },
        ),
    ])
    .card();
