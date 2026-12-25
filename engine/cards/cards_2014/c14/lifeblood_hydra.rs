// Generated from the card store by `just card header`: notes go below the end marker.
//! Lifeblood Hydra {X}{G}{G}{G}
//! Creature — Hydra, 0/0
//!
//! Trample
//! This creature enters with X +1/+1 counters on it.
//! When this creature dies, you gain life and draw cards equal to its power.
// End of the generated card header.
// Provisional (unread 769b2a1e8f52, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LifebloodHydra
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::X,
        )),
        Ability::triggered(&Trigger::DIES).effect(&sequence(&[
            Effect::GainLife {
                player: you(),
                amount: Amount::Power(Objects::This),
            },
            Effect::Draw {
                player: you(),
                count: Amount::Power(Objects::This),
            },
        ])),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1)
            .joined(&[Join::And])
            .refers(&[(1, Reference::It)]),
    ])
    .card();
