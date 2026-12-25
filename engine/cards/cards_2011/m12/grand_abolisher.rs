// Generated from the card store by `just card header`: notes go below the end marker.
//! Grand Abolisher {W}{W}
//! Creature — Human Cleric, 2/2
//!
//! During your turn, your opponents can't cast spells or activate abilities of artifacts,
//! creatures, or enchantments.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CANT_CAST: RuleChange = RuleChange {
    players: Players::EachOpponent,
    what: Governed::CastSpells(Filter::Any),
    when: When::Never,
};

static CANT_ACTIVATE: RuleChange = RuleChange {
    players: Players::EachOpponent,
    what: Governed::ActivateAbilities {
        sources: AbilitySources::Matching(Filter::Types(
            Types::ARTIFACT
                .union(Types::CREATURE)
                .union(Types::ENCHANTMENT),
        )),
        mana_abilities: true,
    },
    when: When::Never,
};

pub static CARD: CardDef = Printed::GrandAbolisher
    .abilities(&[
        Ability::rule_change(&CANT_CAST).only_if(&Condition::TurnOf(Players::You)),
        Ability::rule_change(&CANT_ACTIVATE).only_if(&Condition::TurnOf(Players::You)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
