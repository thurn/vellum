// Generated from the card store by `just card header`: notes go below the end marker.
//! Nowhere to Run {1}{B}
//! Enchantment
//!
//! Flash
//! When this enchantment enters, target creature an opponent controls gets -3/-3 until end of turn.
//! Creatures your opponents control can be the targets of spells and abilities as though they
//! didn't have hexproof. Ward abilities of those creatures don't trigger.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Creatures your opponents control", and then "those creatures".
const THEIR_CREATURES: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::EachOpponent),
]));

pub static CARD: CardDef = Printed::NowhereToRun
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-3, -3)],
                Duration::EndOfTurn,
            )),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::IgnoreHexproof(THEIR_CREATURES),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::TriggerWard(THEIR_CREATURES),
            when: When::Never,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
