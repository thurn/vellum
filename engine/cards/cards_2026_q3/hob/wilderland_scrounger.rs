// Generated from the card store by `just card header`: notes go below the end marker.
//! Wilderland Scrounger {4}{G}
//! Creature — Wolf, 3/6
//!
//! Ferocious — Whenever this creature attacks while you control a creature with power 4 or greater,
//! put a +1/+1 counter on each creature you control.
// End of the generated card header.
// Provisional (unread c4f03a8ef411, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WilderlandScrounger
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .triggers_while(&Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    power_at_least(4),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            CounterKind::PlusOne,
            1,
        ))])
    .flavor_words(&[FlavorWord::new(0, "Ferocious")])
    .card();
