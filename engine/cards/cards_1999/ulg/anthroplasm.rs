// Generated from the card store by `just card header`: notes go below the end marker.
//! Anthroplasm {2}{U}{U}
//! Creature — Shapeshifter, 0/0
//!
//! This creature enters with two +1/+1 counters on it.
//! {X}, {T}: Remove all +1/+1 counters from this creature and put X +1/+1 counters on it.
// End of the generated card header.
// Provisional (unread cff45630aa91, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Anthroplasm
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(2),
        )),
        Ability::activated(Cost::of(mana("{X}"), &[CostPart::TAP])).effect(&sequence(&[
            Effect::Counters(CounterEffect::RemoveCounters {
                objects: this(),
                kind: Some(CounterKind::PlusOne),
                count: Amount::Counters(this(), CounterKind::PlusOne),
                up_to: false,
            }),
            Effect::AddCounters {
                objects: this(),
                kind: CounterKind::PlusOne,
                count: Amount::X,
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
