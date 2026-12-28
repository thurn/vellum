// Generated from the card store by `just card header`: notes go below the end marker.
//! Flame Wave {3}{R}{R}{R}{R}
//! Sorcery
//!
//! Flame Wave deals 4 damage to target player or planeswalker and each creature that player or that
//! planeswalker's controller controls.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

const PLAYER_OR_WALKER: TargetSpec = TargetSpec::one(
    TargetKind::PermanentOrPlayer,
    Filter::Types(Types::PLANESWALKER),
);

pub static CARD: CardDef = Printed::FlameWave
    .abilities(&[Ability::spell()
        .target(&PLAYER_OR_WALKER)
        .effect(&Effect::DealDamage {
            to: target_and_their_creatures(SpecIx::new(0)),
            amount: Amount::Fixed(4),
        })])
    .card();
