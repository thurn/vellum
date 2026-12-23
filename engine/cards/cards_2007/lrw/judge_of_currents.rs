// Generated from the card store by `just card header`: notes go below the end marker.
//! Judge of Currents {1}{W}
//! Creature — Merfolk Wizard, 1/1
//!
//! Whenever a Merfolk you control becomes tapped, you may gain 1 life.
// End of the generated card header.
// Phase draft a9c2728412d6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::becomes_tapped(vellum_card::Subject::A(Filter::All(&[
    Filter::Subtype(Subtype::Merfolk),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::JudgeOfCurrents
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&may(you(), &gain_life(you(), 1)))])
    .card();
