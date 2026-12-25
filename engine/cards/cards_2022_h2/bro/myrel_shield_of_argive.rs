// Generated from the card store by `just card header`: notes go below the end marker.
//! Myrel, Shield of Argive {3}{W}
//! Legendary Creature — Human Soldier, 3/4
//!
//! During your turn, your opponents can't cast spells or activate abilities of artifacts,
//! creatures, or enchantments.
//! Whenever Myrel attacks, create X 1/1 colorless Soldier artifact creature tokens, where X is the
//! number of Soldiers you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Myrel, Shield of Argive
static SOLDIER: CardDef = Token::SoldierTokenC.card();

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

pub static CARD: CardDef = Printed::MyrelShieldOfArgive
    .abilities(&[
        Ability::rule_change(&CANT_CAST).only_if(&Condition::TurnOf(Players::You)),
        Ability::rule_change(&CANT_ACTIVATE).only_if(&Condition::TurnOf(Players::You)),
        Ability::triggered(&Trigger::ATTACKS)
            .where_x()
            .effect(&create_tokens_arriving(
                you(),
                &SOLDIER,
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Soldier),
                    Filter::Whose(&Players::You),
                ]))),
                Arrival::NONE,
            )),
    ])
    .card()
    .creating(&[&SOLDIER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
