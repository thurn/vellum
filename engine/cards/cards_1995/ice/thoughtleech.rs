// Generated from the card store by `just card header`: notes go below the end marker.
//! Thoughtleech {G}{G}
//! Enchantment
//!
//! Whenever an Island an opponent controls becomes tapped, you may gain 1 life.
// End of the generated card header.
// Provisional (unread f8d9e0d603b6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::becomes_tapped(vellum_card::Subject::A(Filter::All(&[
    Filter::Subtype(Subtype::Island),
    Filter::Whose(&Players::EachOpponent),
])));

pub static CARD: CardDef = Printed::Thoughtleech
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&may(you(), &gain_life(you(), 1)))])
    .card();
