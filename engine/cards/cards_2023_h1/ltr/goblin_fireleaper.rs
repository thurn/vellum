// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Fireleaper {1}{R}
//! Creature — Goblin Warrior, 1/1
//!
//! {1}{R}: This creature gets +1/+0 until end of turn.
//! When this creature dies, it deals damage equal to its power to target creature an opponent
//! controls.
// End of the generated card header.
// Provisional (unread 3ce8afc622e3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinFireleaper
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Power(Objects::This),
            }),
    ])
    .card();
