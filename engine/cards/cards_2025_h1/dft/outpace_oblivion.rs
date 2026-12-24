// Generated from the card store by `just card header`: notes go below the end marker.
//! Outpace Oblivion {2}{R}
//! Enchantment
//!
//! Start your engines! (If you have no speed, it starts at 1. It increases once on each of your
//! turns when an opponent loses life. Max speed is 4.)
//! When this enchantment enters, it deals 5 damage to up to one target creature or planeswalker.
//! {2}, Sacrifice this enchantment: It deals 2 damage to each player who doesn't have max speed.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURE_OR_PLANESWALKER: Filter = Filter::Types(Types::CREATURE.union(Types::PLANESWALKER));

pub static CARD: CardDef = Printed::OutpaceOblivion
    .abilities(&[
        Ability::start_your_engines(),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                CREATURE_OR_PLANESWALKER,
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(5),
            }),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE])).effect(
            &Effect::DealDamage {
                to: Recipients::PlayersWho(
                    each_player(),
                    &Condition::Compare(
                        Amount::Speed(Players::You),
                        Comparison::LessThan,
                        Amount::Fixed(4),
                    ),
                ),
                amount: Amount::Fixed(2),
            },
        ),
    ])
    .card();
