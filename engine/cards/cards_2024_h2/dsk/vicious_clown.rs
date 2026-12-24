// Generated from the card store by `just card header`: notes go below the end marker.
//! Vicious Clown {2}{R}
//! Creature — Human Clown, 2/3
//!
//! Whenever another creature you control with power 2 or less enters, this creature gets +2/+0
//! until end of turn.
// End of the generated card header.
// Provisional (unread 9359c342a761, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        power_at_most(2),
    ])),
);

pub static CARD: CardDef = Printed::ViciousClown
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        this(),
        &[Modification::ModifyPt(2, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
