// Generated from the card store by `just card header`: notes go below the end marker.
//! Crossroads Watcher {2}{G}
//! Creature — Kithkin Ranger, 3/3
//!
//! Trample
//! Whenever another creature you control enters, this creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 57026e9eb538, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::CrossroadsWatcher
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        this(),
        &[Modification::ModifyPt(1, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
