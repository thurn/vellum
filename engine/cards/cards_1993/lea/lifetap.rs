// Generated from the card store by `just card header`: notes go below the end marker.
//! Lifetap {U}{U}
//! Enchantment
//!
//! Whenever a Forest an opponent controls becomes tapped, you gain 1 life.
// End of the generated card header.
// Phase draft 1e9455eac7dc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::becomes_tapped(vellum_card::Subject::A(Filter::All(&[
    Filter::Subtype(Subtype::Forest),
    Filter::Whose(&Players::EachOpponent),
])));

pub static CARD: CardDef = Printed::Lifetap
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&gain_life(you(), 1))])
    .card();
