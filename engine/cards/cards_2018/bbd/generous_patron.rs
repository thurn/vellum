// Generated from the card store by `just card header`: notes go below the end marker.
//! Generous Patron {2}{G}
//! Creature — Elf Advisor, 1/4
//!
//! When this creature enters, support 2. (Put a +1/+1 counter on each of up to two other target
//! creatures.)
//! Whenever you put one or more counters on a creature you don't control, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::counters_put(
    None,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Whose(&Players::You)),
    ])),
)
.batched()
.whose(Players::You);

pub static CARD: CardDef = Printed::GenerousPatron
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(
                &TargetSpec::up_to(2, TargetKind::Permanent, Filter::Types(Types::CREATURE))
                    .other(),
            )
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::triggered(&TRIGGER_0).effect(&draw(you(), 1)),
    ])
    .card();

