// Generated from the card store by `just card header`: notes go below the end marker.
//! Zuri, Warrior of Wakanda {1}{G}
//! Legendary Creature — Human Warrior Hero, 2/2
//!
//! Trample
//! Whenever you cast an artifact spell with mana value 4 or greater, put a +1/+1 counter on each
//! creature you control.
// End of the generated card header.
// Provisional (unread edf895defa19, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::casts(
    Players::You,
    const { Filter::All(&[Filter::Types(Types::ARTIFACT), mana_value_at_least(4)]) },
);

pub static CARD: CardDef = Printed::ZuriWarriorOfWakanda
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&add_counters(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        CounterKind::PlusOne,
        1,
    ))])
    .card();
