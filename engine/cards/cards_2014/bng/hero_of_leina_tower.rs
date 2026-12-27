// Generated from the card store by `just card header`: notes go below the end marker.
//! Hero of Leina Tower {G}
//! Creature — Human Warrior, 1/1
//!
//! Heroic — Whenever you cast a spell that targets this creature, you may pay {X}. If you do, put X
//! +1/+1 counters on this creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeroOfLeinaTower
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, targets_this()))
            .heroic()
            .effect(&sequence(&[
                may_pay(you(), mana("{X}")),
                if_then(
                    if_you_do(),
                    &Effect::AddCounters {
                        objects: this(),
                        kind: CounterKind::PlusOne,
                        count: Amount::ThatMany,
                    },
                ),
            ])),
    ])
    .card();
