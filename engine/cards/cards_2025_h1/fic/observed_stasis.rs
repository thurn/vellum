// Generated from the card store by `just card header`: notes go below the end marker.
//! Observed Stasis {3}{U}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature an opponent controls
//! When this Aura enters, remove enchanted creature from combat. Then draw a card for each tapped
//! creature its controller controls.
//! Enchanted creature loses all abilities and can't attack or block.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ObservedStasis
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
        ]))),
        Ability::triggered(&Trigger::ENTERS).effect(&sequence(&[
            Effect::Keyword(&KeywordEffect::Combat(CombatEffect::RemoveFromCombat(
                Objects::AttachedTo,
            ))),
            Effect::Draw {
                player: you(),
                count: Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Tapped,
                    Filter::Whose(&Players::ControllerOf(Objects::AttachedTo)),
                ]))),
            },
        ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::LoseAllAbilities],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::AttachedTo),
            when: When::Never,
        })
        .in_paragraph_before(),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::StopThen])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
