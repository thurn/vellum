// Generated from the card store by `just card header`: notes go below the end marker.
//! Hamletback Goliath {6}{R}
//! Creature — Giant Warrior, 6/6
//!
//! Whenever another creature enters, you may put X +1/+1 counters on this creature, where X is that
//! creature's power.
// End of the generated card header.
// Provisional (unread bc07fe34ccb6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HamletbackGoliath
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Enters,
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
