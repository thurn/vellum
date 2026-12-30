// Generated from the card store by `just card header`: notes go below the end marker.
//! Task Mage Assembly {2}{R}
//! Enchantment
//!
//! When there are no creatures on the battlefield, sacrifice this enchantment.
//! {2}: This enchantment deals 1 damage to target creature. Any player may activate this ability
//! but only as a sorcery.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TaskMageAssembly
    .abilities(&[
        Ability::triggered(&Trigger::state(&Condition::Compare(
            Amount::Count(&permanents(Filter::Types(Types::CREATURE))),
            Comparison::Equal,
            Amount::Fixed(0),
        )))
        .effect(&sacrifice(this())),
        Ability::activated(Cost::mana(mana("{2}")))
            .any_player()
            .as_a_sorcery()
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(1),
            }),
    ])
    .card();
