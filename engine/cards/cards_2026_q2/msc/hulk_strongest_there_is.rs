// Generated from the card store by `just card header`: notes go below the end marker.
//! Hulk, Strongest There Is {2}{G}{G}
//! Legendary Creature — Gamma Berserker Hero, 3/3
//!
//! Trample
//! Hulk enters with a +1/+1 counter on him.
//! At the beginning of your upkeep, double the number of +1/+1 counters on each Gamma creature you
//! control.
// End of the generated card header.
// Provisional (unread d915c026471d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HulkStrongestThereIs
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        )),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(
            &double_counters(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Gamma),
                    Filter::Whose(&Players::You),
                ])),
                CounterKind::PlusOne,
            ),
        ),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
