// Generated from the card store by `just card header`: notes go below the end marker.
//! Thundering Djinn {3}{U}{R}
//! Creature — Djinn, 3/4
//!
//! Flying
//! Whenever this creature attacks, it deals damage to any target equal to the number of cards
//! you've drawn this turn.
// End of the generated card header.
// Provisional (unread 8e1d4728ed2b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::ThunderingDjinn
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .recipient_first()
        .target(&TargetSpec::any_target())
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::Tally(Players::You, Tally::CardsDrawn, Span::ThisTurn),
        })])
    .card();
