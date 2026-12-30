// Generated from the card store by `just card header`: notes go below the end marker.
//! Soulsworn Spirit {3}{U}
//! Creature — Spirit, 2/1
//!
//! This creature can't be blocked.
//! When this creature enters, detain target creature an opponent controls. (Until your next turn,
//! that creature can't attack or block and its activated abilities can't be activated.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEIRS: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::EachOpponent),
]);

pub static CARD: CardDef = Printed::SoulswornSpirit
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::permanent(THEIRS))
            .effect(&Effect::Keyword(&KeywordEffect::Designation(
                DesignationEffect::Detain(target()),
            ))),
    ])
    .card();
