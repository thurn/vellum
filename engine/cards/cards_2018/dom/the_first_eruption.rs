// Generated from the card store by `just card header`: notes go below the end marker.
//! The First Eruption {2}{R}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — This Saga deals 1 damage to each creature without flying.
//! II — Add {R}{R}.
//! III — Sacrifice a Mountain. If you do, this Saga deals 3 damage to each creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheFirstEruption
    .abilities(&[
        Ability::chapter(1).effect(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Keywords(Keywords::FLYING)),
            ]))),
            amount: Amount::Fixed(1),
        }),
        Ability::chapter(2).effect(&add_mana_of_kind(you(), ManaColor::Red, Amount::Fixed(2))),
        Ability::chapter(3).effect(&sequence(&[
            sacrifice_chosen(you(), Filter::Subtype(Subtype::Mountain), 1),
            if_then(
                Condition::Did,
                &Effect::DealDamage {
                    to: Recipients::Permanents(permanents(Filter::Types(Types::CREATURE))),
                    amount: Amount::Fixed(3),
                },
            ),
        ])),
    ])
    .card();
