// Generated from the card store by `just card header`: notes go below the end marker.
//! Thoughtleech {G}{G}
//! Enchantment
//!
//! Whenever an Island an opponent controls becomes tapped, you may gain 1 life.
// End of the generated card header.
// Phase draft f8d9e0d603b6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::becomes_tapped(vellum_card::Subject::A(Filter::All(&[
    Filter::Subtype(Subtype::Island),
    Filter::Whose(&Players::EachOpponent),
])));

pub static CARD: CardDef = Printed::Thoughtleech
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&may(you(), &gain_life(you(), 1)))])
    .card();
