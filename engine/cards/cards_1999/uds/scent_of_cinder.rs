// Generated from the card store by `just card header`: notes go below the end marker.
//! Scent of Cinder {1}{R}
//! Sorcery
//!
//! Reveal any number of red cards in your hand. Scent of Cinder deals X damage to any target, where
//! X is the number of cards revealed this way.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::ScentOfCinder
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            Effect::Choice(ChoiceEffect::MayRevealAnyNumberFromHand {
                filter: Filter::Colors(Colors::RED),
            }),
            Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::ThatMany,
            },
        ]))])
    .card();
