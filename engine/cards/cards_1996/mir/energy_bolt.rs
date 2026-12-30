// Generated from the card store by `just card header`: notes go below the end marker.
//! Energy Bolt {X}{R}{W}
//! Sorcery
//!
//! Choose one —
//! • Energy Bolt deals X damage to target player or planeswalker.
//! • Target player gains X life.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::EnergyBolt
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::X,
            },
            &[TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::PLANESWALKER),
            )],
        ),
        Mode::new(
            &Effect::GainLife {
                player: target_player(),
                amount: Amount::X,
            },
            &[TargetSpec::player()],
        ),
    ]))])
    .card();
