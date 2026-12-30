// Generated from the card store by `just card header`: notes go below the end marker.
//! Volrath's Curse {1}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can't attack or block, and its activated abilities can't be activated. That
//! creature's controller may sacrifice a permanent of their choice for that player to ignore this
//! effect until end of turn.
//! {1}{U}: Return this Aura to its owner's hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VolrathsCurse
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::AttachedTo),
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
        Ability::pay_to_ignore_as_enchanted(Cost::of_parts(&[CostPart::sacrifice(Filter::Any)]))
            .in_paragraph_before(),
        Ability::activated(Cost::mana(mana("{1}{U}"))).effect(&return_to_hand(this())),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
