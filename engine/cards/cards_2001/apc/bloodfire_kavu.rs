// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodfire Kavu {2}{R}{R}
//! Creature — Kavu, 2/2
//!
//! {R}, Sacrifice this creature: It deals 2 damage to each creature.
// End of the generated card header.
// Provisional (unread 2c5abe70e6ef, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodfireKavu
    .abilities(&[
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::SACRIFICE])).effect(
            &Effect::DealDamage {
                to: Recipients::Permanents(permanents(Filter::Types(Types::CREATURE))),
                amount: Amount::Fixed(2),
            },
        ),
    ])
    .card();
