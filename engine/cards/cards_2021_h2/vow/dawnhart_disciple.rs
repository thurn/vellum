// Generated from the card store by `just card header`: notes go below the end marker.
//! Dawnhart Disciple {1}{G}
//! Creature — Human Warlock, 2/2
//!
//! Whenever another Human you control enters, this creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 42c12cdf3461: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Human),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::DawnhartDisciple
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        this(),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
