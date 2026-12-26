// Generated from the card store by `just card header`: notes go below the end marker.
//! Fires of Invention {3}{R}
//! Enchantment
//!
//! You can cast spells only during your turn and you can cast no more than two spells each turn.
//! You may cast spells with mana value less than or equal to the number of lands you control
//! without paying their mana costs.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The number of lands you control": the caster's, who is "you".
const LANDS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Whose(&Players::ThatPlayer),
])));

pub static CARD: CardDef = Printed::FiresOfInvention
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastSpells(Filter::Any),
            when: When::Never,
        })
        .only_if(&Condition::Not(&Condition::TurnOf(Players::You))),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::SpellCap {
                spells: Filter::Any,
                limit: 2,
            },
            when: When::Never,
        })
        .in_paragraph_before(),
        Ability::rule_change(&RuleChange::cast_without_paying(
            Players::You,
            Filter::stat(
                Stat::ManaValue,
                Comparison::AtMost,
                StatValue::Amount(&LANDS),
            ),
            None,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
