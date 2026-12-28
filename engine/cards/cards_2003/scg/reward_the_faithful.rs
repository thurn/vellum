// Generated from the card store by `just card header`: notes go below the end marker.
//! Reward the Faithful {W}
//! Instant
//!
//! Any number of target players each gain life equal to the greatest mana value among permanents
//! you control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::RewardTheFaithful
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player().range(0, u8::MAX))
        .effect(&Effect::GainLife {
            player: Players::Target(SpecIx::new(0)),
            amount: Amount::Greatest(
                Stat::ManaValue,
                &permanents(Filter::Whose(&Players::You)),
            ),
        })])
    .card();
