// Generated from the card store by `just card header`: notes go below the end marker.
//! City of Solitude {2}{G}
//! Enchantment
//!
//! Players can cast spells and activate abilities only during their own turns.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CityOfSolitude
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::CastSpells(Filter::Any),
            when: When::OnlyOnOwnTurn,
        }),
        // Mana abilities too, and abilities of cards in any zone.
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::ActivateAbilities {
                sources: AbilitySources::Any,
                mana_abilities: true,
            },
            when: When::OnlyOnOwnTurn,
        })
        .in_paragraph_before(),
    ])
    .card();
