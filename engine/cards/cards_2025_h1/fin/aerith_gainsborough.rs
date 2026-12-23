// Generated from the card store by `just card header`: notes go below the end marker.
//! Aerith Gainsborough {2}{W}
//! Legendary Creature — Human Cleric, 2/2
//!
//! Lifelink
//! Whenever you gain life, put a +1/+1 counter on Aerith Gainsborough.
//! When Aerith Gainsborough dies, put X +1/+1 counters on each legendary creature you control,
//! where X is the number of +1/+1 counters on Aerith Gainsborough.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AerithGainsborough
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
        Ability::triggered(&Trigger::DIES).effect(&Effect::AddCounters {
            objects: permanents(Filter::All(&[
                creature(),
                yours(),
                Filter::Supertypes(Supertypes::LEGENDARY),
            ])),
            kind: CounterKind::PlusOne,
            count: Amount::Counters(Objects::This, CounterKind::PlusOne),
        }),
    ])
    .card();
