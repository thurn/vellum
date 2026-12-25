// Generated from the card store by `just card header`: notes go below the end marker.
//! Kazarov, Sengir Pureblood {5}{B}{B}
//! Legendary Creature — Vampire, 4/4
//!
//! Flying
//! Whenever a creature an opponent controls is dealt damage, put a +1/+1 counter on Kazarov.
//! {3}{R}: Kazarov deals 2 damage to target creature.
// End of the generated card header.
// Provisional (unread b1811ab9e120, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KazarovSengirPureblood
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::is_dealt_damage(
            vellum_card::Subject::A(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])),
            false,
        ))
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::mana(mana("{3}{R}")))
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(2),
            }),
    ])
    .card();
