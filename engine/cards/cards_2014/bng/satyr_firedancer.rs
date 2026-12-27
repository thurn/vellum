// Generated from the card store by `just card header`: notes go below the end marker.
//! Satyr Firedancer {1}{R}
//! Enchantment Creature — Satyr, 1/1
//!
//! Whenever an instant or sorcery spell you control deals damage to an opponent, this creature
//! deals that much damage to target creature that player controls.
// End of the generated card header.
// Provisional (unread 3abf60c057c4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::SatyrFiredancer
    .abilities(&[Ability::triggered(
        &Trigger::deals_damage(
            Subject::A(Filter::AnyOf(&[
                Filter::All(&[Filter::Types(Types::INSTANT), Filter::Whose(&Players::You)]),
                Filter::All(&[Filter::Types(Types::SORCERY), Filter::Whose(&Players::You)]),
            ])),
            Dealing::Any,
            DealtTo::Player,
        )
        .whose(Players::EachOpponent),
    )
    .target(
        &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
            .that_player_controls(),
    )
    .effect(&Effect::DealDamage {
        to: Recipients::Permanents(target()),
        amount: Amount::Carried,
    })])
    .card();
