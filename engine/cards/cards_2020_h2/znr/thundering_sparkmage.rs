// Generated from the card store by `just card header`: notes go below the end marker.
//! Thundering Sparkmage {3}{R}
//! Creature — Human Wizard, 2/2
//!
//! When this creature enters, it deals X damage to target creature or planeswalker, where X is the
//! number of creatures in your party. (Your party consists of up to one each of Cleric, Rogue,
//! Warrior, and Wizard.)
// End of the generated card header.
// Provisional (unread f7c60f6c29e1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThunderingSparkmage
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .where_x()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Party(Players::You),
        })])
    .card();
