// Generated from the card store by `just card header`: notes go below the end marker.
//! Ire of Kaminari {3}{R}
//! Instant — Arcane
//!
//! Ire of Kaminari deals damage to any target equal to the number of Arcane cards in your
//! graveyard.
// End of the generated card header.
// Provisional (unread 9af4862e6d43, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::IreOfKaminari
    .abilities(&[Ability::spell()
        .recipient_first()
        .target(&TargetSpec::any_target())
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Subtype(Subtype::Arcane),
            )),
        })])
    .card();
