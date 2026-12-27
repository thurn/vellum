// Generated from the card store by `just card header`: notes go below the end marker.
//! Boros Battleshaper {5}{R}{W}
//! Creature — Minotaur Soldier, 5/5
//!
//! At the beginning of each combat, up to one target creature attacks or blocks this combat if able
//! and up to one target creature can't attack or block this combat.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BorosBattleshaper
    .abilities(&[Ability::triggered(&Trigger::step(
        TurnStep::BeginningOfCombat,
        Players::EachPlayer,
    ))
    .targeting(&[
        TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE)),
        TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE)),
    ])
    .effect(&sequence(&[
        change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::MustAttack(target()),
                when: When::AsUsual,
            },
            Duration::EndOfCombat,
        ),
        change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BlocksAnyIfAble(target()),
                when: When::AsUsual,
            },
            Duration::EndOfCombat,
        ),
        change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::AttackOrBlock(nth_target(1)),
                when: When::Never,
            },
            Duration::EndOfCombat,
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
