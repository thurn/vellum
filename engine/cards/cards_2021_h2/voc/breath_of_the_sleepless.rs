// Generated from the card store by `just card header`: notes go below the end marker.
//! Breath of the Sleepless {3}{U}
//! Enchantment
//!
//! You may cast Spirit spells as though they had flash.
//! Whenever you cast a creature spell during an opponent's turn, tap up to one target creature.
// End of the generated card header.
// Provisional (unread fd17f28f364d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BreathOfTheSleepless
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastSpells(Filter::Subtype(Subtype::Spirit)),
            when: When::AsInstant,
        }),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Types(Types::CREATURE),
        ))
        .triggers_while(&Condition::TurnOf(Players::EachOpponent))
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&Effect::Tap(target())),
    ])
    .card();
