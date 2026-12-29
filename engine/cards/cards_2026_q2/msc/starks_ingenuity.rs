// Generated from the card store by `just card header`: notes go below the end marker.
//! Stark's Ingenuity {2}{U}
//! Enchantment — Aura
//!
//! Enchant creature you control
//! When this Aura enters, you may pay {X}. If you do, draw X cards.
//! Whenever you draw a card, put a +1/+1 counter on enchanted creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StarksIngenuity
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        Ability::triggered(&Trigger::ENTERS).effect(&sequence(&[
            may_pay(you(), mana("{X}")),
            if_then(
                if_you_do(),
                &Effect::Draw {
                    player: you(),
                    count: Amount::ThatMany,
                },
            ),
        ])),
        Ability::triggered(&const { Trigger::draws(Players::You) }).effect(&add_counters(
            Objects::AttachedTo,
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
