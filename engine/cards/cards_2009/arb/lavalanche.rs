// Generated from the card store by `just card header`: notes go below the end marker.
//! Lavalanche {X}{B}{R}{G}
//! Sorcery
//!
//! Lavalanche deals X damage to target player or planeswalker and each creature that player or that
//! planeswalker's controller controls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::Lavalanche
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&Effect::DealDamage {
            to: target_and_their_creatures(SpecIx::new(0)),
            amount: Amount::X,
        })])
    .card();
