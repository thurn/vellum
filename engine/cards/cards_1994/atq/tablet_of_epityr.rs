// Generated from the card store by `just card header`: notes go below the end marker.
//! Tablet of Epityr {1}
//! Artifact
//!
//! Whenever an artifact you control is put into a graveyard from the battlefield, you may pay {1}.
//! If you do, you gain 1 life.
// End of the generated card header.
// Phase draft 34cbf66a1e60: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::TabletOfEpityr
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&sequence(&[
        may_pay(you(), mana("{1}")),
        if_then(if_you_do(), &gain_life(you(), 1)),
    ]))])
    .card();
