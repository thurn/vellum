// Generated from the card store by `just card header`: notes go below the end marker.
//! Blightning {1}{B}{R}
//! Sorcery
//!
//! Blightning deals 3 damage to target player or planeswalker. That player or that planeswalker's
//! controller discards two cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::Blightning
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Fixed(3),
            },
            discard(Players::TargetOrController(SpecIx::new(0)), 2),
        ]))])
    .card();
