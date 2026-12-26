// Generated from the card store by `just card header`: notes go below the end marker.
//! Crackle with Power {X}{X}{X}{R}{R}
//! Sorcery
//!
//! Crackle with Power deals five times X damage to each of up to X targets.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

const FIVE_TIMES_X: Amount = Amount::Times(5, &Amount::X);

pub static CARD: CardDef = Printed::CrackleWithPower
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to_x(
            TargetKind::PermanentOrPlayer,
            Filter::Types(
                Types::CREATURE
                    .union(Types::PLANESWALKER)
                    .union(Types::BATTLE),
            ),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: FIVE_TIMES_X,
        })])
    .card();
