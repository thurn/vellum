// Generated from the card store by `just card header`: notes go below the end marker.
//! Hand to Hand {2}{R}
//! Enchantment
//!
//! During combat, players can't cast instant spells or activate abilities that aren't mana
//! abilities.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "During combat".
const COMBAT: Condition = Condition::During {
    turn: None,
    point: TurnPoint::Phase(TurnPhase::Combat),
};

pub static CARD: CardDef = Printed::HandToHand
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::CastSpells(Filter::Types(Types::INSTANT)),
            when: When::Never,
        })
        .only_if(&COMBAT),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::ActivateAbilities {
                sources: AbilitySources::Any,
                mana_abilities: false,
            },
            when: When::Never,
        })
        .only_if(&COMBAT),
    ])
    .card();
