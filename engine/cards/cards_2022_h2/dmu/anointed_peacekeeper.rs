// Generated from the card store by `just card header`: notes go below the end marker.
//! Anointed Peacekeeper {2}{W}
//! Creature — Human Cleric, 3/3
//!
//! Vigilance
//! As this creature enters, look at an opponent's hand, then choose any card name.
//! Spells your opponents cast with the chosen name cost {2} more to cast.
//! Activated abilities of sources with the chosen name cost {2} more to activate unless they're
//! mana abilities.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnointedPeacekeeper
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::replacing(&Replacement::LOOK_AT_OPPONENTS_HAND),
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CardName))
            .in_paragraph_before(),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::EachOpponent,
            Filter::Chosen(ChosenKind::CardName),
            SpellCost::More(2),
        )),
        Ability::rule_change(&RuleChange::ability_costs(
            Players::EachPlayer,
            AbilityCost {
                sources: AbilitySources::Named(Named::Chosen),
                mana_abilities: false,
                less: 0,
                min_mana: 0,
                more: 2,
                only: CostedAbilities::Any,
                targeting: None,
            },
        )),
    ])
    .card();
