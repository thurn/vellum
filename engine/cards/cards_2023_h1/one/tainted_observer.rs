// Generated from the card store by `just card header`: notes go below the end marker.
//! Tainted Observer {1}{G}{U}
//! Creature — Phyrexian Bird, 2/3
//!
//! Flying
//! Toxic 1 (Players dealt combat damage by this creature also get a poison counter.)
//! Whenever another creature you control enters, you may pay {2}. If you do, proliferate. (Choose
//! any number of permanents and/or players, then give each another counter of each kind already
//! there.)
// End of the generated card header.
// Provisional (unread aa5418fb8c72, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::TaintedObserver
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::toxic(1),
        Ability::triggered(&TRIGGER_0).effect(&sequence(&[
            may_pay(you(), mana("{2}")),
            if_then(if_you_do(), &Effect::Proliferate),
        ])),
    ])
    .card();
