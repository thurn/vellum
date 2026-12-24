// Generated from the card store by `just card header`: notes go below the end marker.
//! Heirloom Epic {1}
//! Artifact — Book
//!
//! {4}, {T}: Draw a card. For each mana in this ability's activation cost, you may tap an untapped
//! creature you control rather than pay that mana. Activate only as a sorcery.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeirloomEpic
    .abilities(&[Ability::activated(Cost::of(
        mana("{4}"),
        &[CostPart::TAP, CostPart::creatures_pay_mana()],
    ))
    .as_a_sorcery()
    .effect(&draw(you(), 1))])
    .card();
