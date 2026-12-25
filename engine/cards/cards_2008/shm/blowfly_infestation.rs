// Generated from the card store by `just card header`: notes go below the end marker.
//! Blowfly Infestation {2}{B}
//! Enchantment
//!
//! Whenever a creature dies, if it had a -1/-1 counter on it, put a -1/-1 counter on target
//! creature.
// End of the generated card header.
// Provisional (unread 7876bef4baeb, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlowflyInfestation
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
            )
        },
    )
    .only_if(&Condition::Is(
        Objects::TriggeredOn,
        with_counter(CounterKind::MinusOne),
    ))
    .target(&TargetSpec::creature())
    .effect(&add_counters(target(), CounterKind::MinusOne, 1))])
    .card();
