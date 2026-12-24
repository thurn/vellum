// Generated from the card store by `just card header`: notes go below the end marker.
//! Umara Raptor {2}{U}
//! Creature — Bird Ally, 1/1
//!
//! Flying
//! Whenever this creature or another Ally you control enters, you may put a +1/+1 counter on this
//! creature.
// End of the generated card header.
// Provisional (unread 41584e5c1f9d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Ally),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::UmaraRaptor
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .effect(&may(you(), &add_counters(this(), CounterKind::PlusOne, 1)))])
    .card();
