// Generated from the card store by `just card header`: notes go below the end marker.
//! Lifeblood {2}{W}{W}
//! Enchantment
//!
//! Whenever a Mountain an opponent controls becomes tapped, you gain 1 life.
// End of the generated card header.
// Phase draft 22b9fdd50401: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::becomes_tapped(vellum_card::Subject::A(Filter::All(&[
    Filter::Subtype(Subtype::Mountain),
    Filter::Whose(&Players::EachOpponent),
])));

pub static CARD: CardDef = Printed::Lifeblood
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&gain_life(you(), 1))])
    .card();
