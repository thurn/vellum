// Generated from the card store by `just card header`: notes go below the end marker.
//! No Mercy {2}{B}{B}
//! Enchantment
//!
//! Whenever a creature deals damage to you, destroy it.
// End of the generated card header.
// Provisional (unread df76ce676eaf, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::NoMercy
    .abilities(&[Ability::triggered(&Trigger::deals_damage_to(
        Subject::A(Filter::Types(Types::CREATURE)),
        Players::You,
        false,
    ))
    .effect(&destroy(that_card()))])
    .card();
