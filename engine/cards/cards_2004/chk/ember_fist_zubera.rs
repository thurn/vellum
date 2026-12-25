// Generated from the card store by `just card header`: notes go below the end marker.
//! Ember-Fist Zubera {1}{R}
//! Creature — Zubera Spirit, 1/2
//!
//! When this creature dies, it deals damage to any target equal to the number of Zubera that died
//! this turn.
// End of the generated card header.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::EmberFistZubera
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .recipient_first()
        .target(&TargetSpec::any_target())
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::Tally(
                Players::EachPlayer,
                Tally::ZoneMoves(ZoneMoves::died(&Filter::Subtype(Subtype::Zubera))),
                Span::ThisTurn,
            ),
        })])
    .card();
