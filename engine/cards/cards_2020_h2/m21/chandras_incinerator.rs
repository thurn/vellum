// Generated from the card store by `just card header`: notes go below the end marker.
//! Chandra's Incinerator {5}{R}
//! Creature — Elemental, 6/6
//!
//! This spell costs {X} less to cast, where X is the total amount of noncombat damage dealt to your
//! opponents this turn.
//! Trample
//! Whenever a source you control deals noncombat damage to an opponent, this creature deals that
//! much damage to target creature or planeswalker that player controls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

/// "The total amount of noncombat damage dealt to your opponents this turn."
const DEALT_TO_OPPONENTS: Amount = Amount::Tally(
    Players::EachOpponent,
    Tally::NoncombatDamageTaken,
    Span::ThisTurn,
);

pub static CARD: CardDef = Printed::ChandrasIncinerator
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::rule_change(&RuleChange::costs_less_for_each(&DEALT_TO_OPPONENTS)).on_the_stack(),
        Ability::triggered(
            &Trigger::deals_damage(
                Subject::A(Filter::Whose(&Players::You)),
                Dealing::Noncombat,
                DealtTo::Player,
            )
            .whose(Players::EachOpponent),
        )
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]),
            )
            .that_player_controls(),
        )
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Carried,
        }),
    ])
    .card();
