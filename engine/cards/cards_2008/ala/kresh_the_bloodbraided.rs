// Generated from the card store by `just card header`: notes go below the end marker.
//! Kresh the Bloodbraided {2}{B}{R}{G}
//! Legendary Creature — Human Warrior, 3/3
//!
//! Whenever another creature dies, you may put X +1/+1 counters on Kresh, where X is that
//! creature's power.
// End of the generated card header.
// Provisional (unread ef4c166febfc, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KreshTheBloodbraided
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
            )
        },
    )
    .where_x()
    .effect(&may(
        you(),
        &Effect::AddCounters {
            objects: this(),
            kind: CounterKind::PlusOne,
            count: Amount::Power(Objects::TriggeredOn),
        },
    ))])
    .card();
