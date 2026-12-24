// Generated from the card store by `just card header`: notes go below the end marker.
//! Traumatic Critique {X}{U}{R}
//! Instant
//!
//! Traumatic Critique deals X damage to any target. Draw two cards, then discard a card.
// End of the generated card header.
// Provisional (unread 268b77140b32, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::TraumaticCritique
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::X,
            },
            draw(you(), 2),
            discard(you(), 1),
        ]))])
    .card();
