// Generated from the card store by `just card header`: notes go below the end marker.
//! Master the Way {3}{U}{R}
//! Sorcery
//!
//! Draw a card. Master the Way deals damage to any target equal to the number of cards in your
//! hand.
// End of the generated card header.
// Provisional (unread 2d892e2702a7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::MasterTheWay
    .abilities(&[Ability::spell()
        .recipient_first()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            draw(you(), 1),
            Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Count(&hand_of(&Players::You)),
            },
        ]))])
    .card();
