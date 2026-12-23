// Generated from the card store by `just card header`: notes go below the end marker.
//! Southern Air Temple {3}{W}
//! Legendary Enchantment — Shrine
//!
//! When Southern Air Temple enters, put X +1/+1 counters on each creature you control, where X is
//! the number of Shrines you control.
//! Whenever another Shrine you control enters, put a +1/+1 counter on each creature you control.
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const SHRINE_YOU_CONTROL: Filter = Filter::All(&[
    Filter::Subtype(Subtype::Shrine),
    Filter::Whose(&Players::You),
]);
const SHRINES: Amount = Amount::Count(&permanents(SHRINE_YOU_CONTROL));
const ANOTHER_SHRINE_ENTERS: Trigger =
    Trigger::of(TriggerEvent::Enters, Subject::Another(SHRINE_YOU_CONTROL));

const CREATURES: Objects = permanents(creature_you_control());

pub static CARD: CardDef = Printed::SouthernAirTemple
    .abilities(&[
        when_enters(&Effect::AddCounters {
            objects: CREATURES,
            kind: CounterKind::PlusOne,
            count: SHRINES,
        }),
        Ability::triggered(&ANOTHER_SHRINE_ENTERS).effect(&add_counters(
            CREATURES,
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
