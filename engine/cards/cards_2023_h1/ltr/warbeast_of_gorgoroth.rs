// Generated from the card store by `just card header`: notes go below the end marker.
//! Warbeast of Gorgoroth {4}{R}
//! Creature — Beast, 5/4
//!
//! Whenever this creature or another creature you control with power 4 or greater dies, amass Orcs
//! 2. (Put two +1/+1 counters on an Army you control. It's also an Orc. If you don't control an
//! Army, create a 0/0 black Orc Army creature token first.)
// End of the generated card header.
// Provisional (unread c400a3e5d254, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        power_at_least(4),
    ])),
);

pub static CARD: CardDef = Printed::WarbeastOfGorgoroth
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&amass(crate::tokens::ORCS, 2))])
    .card()
    .creating(&[&crate::tokens::ORC_ARMY]);
