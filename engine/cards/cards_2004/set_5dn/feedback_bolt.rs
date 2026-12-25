// Generated from the card store by `just card header`: notes go below the end marker.
//! Feedback Bolt {4}{R}
//! Instant
//!
//! Feedback Bolt deals damage to target player or planeswalker equal to the number of artifacts you
//! control.
// End of the generated card header.
// Provisional (unread bd326a0afbd0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::FeedbackBolt
    .abilities(&[Ability::spell()
        .recipient_first()
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ]))),
        })])
    .card();
