// Generated from the card store by `just card header`: notes go below the end marker.
//! Dissipation Field {2}{U}{U}
//! Enchantment
//!
//! Whenever a permanent deals damage to you, return it to its owner's hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::DissipationField
    .abilities(&[Ability::triggered(&Trigger::deals_damage_to(
        Subject::A(Filter::InZone(Zone::Battlefield)),
        Players::You,
        false,
    ))
    .effect(&return_to_hand(that_card()))])
    .card();
