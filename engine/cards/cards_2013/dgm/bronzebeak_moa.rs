// Generated from the card store by `just card header`: notes go below the end marker.
//! Bronzebeak Moa {2}{G}{W}
//! Creature — Bird, 2/2
//!
//! Whenever another creature you control enters, this creature gets +3/+3 until end of turn.
// End of the generated card header.
// Provisional (unread 52f4ab1ad7d9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::BronzebeakMoa
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        this(),
        &[Modification::ModifyPt(3, 3)],
        Duration::EndOfTurn,
    ))])
    .card();
