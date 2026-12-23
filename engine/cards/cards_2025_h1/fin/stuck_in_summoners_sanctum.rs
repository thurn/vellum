// Generated from the card store by `just card header`: notes go below the end marker.
//! Stuck in Summoner's Sanctum {2}{U}
//! Enchantment — Aura
//!
//! Flash
//! Enchant artifact or creature
//! When this Aura enters, tap enchanted permanent.
//! Enchanted permanent doesn't untap during its controller's untap step and its activated abilities
//! can't be activated.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StuckInSummonersSanctum
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(
            Types::ARTIFACT.union(Types::CREATURE),
        ))),
        when_enters(&Effect::Tap(Objects::AttachedTo)),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::AttachedTo),
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::ActivateAbilities {
                sources: AbilitySources::AttachedTo,
                mana_abilities: true,
            },
            when: When::Never,
        })
        .in_paragraph_before(),
    ])
    .card();
