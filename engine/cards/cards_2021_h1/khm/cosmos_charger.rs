// Generated from the card store by `just card header`: notes go below the end marker.
//! Cosmos Charger {3}{U}
//! Creature — Horse Spirit, 3/3
//!
//! Flash
//! Flying
//! Foretelling cards from your hand costs {1} less and can be done on any player's turn.
//! Foretell {2}{U} (During your turn, you may pay {2} and exile this card from your hand face down.
//! Cast it on a later turn for its foretell cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CHEAPER: RuleChange = RuleChange::ability_costs(
    Players::You,
    AbilityCost {
        sources: AbilitySources::Any,
        mana_abilities: false,
        less: 1,
        min_mana: 0,
        more: 0,
        only: CostedAbilities::Foretell,
        targeting: None,
    },
);

static ANY_TURN: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::Player(PlayerRules::FORETELL_ANY_TURN),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::CosmosCharger
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[
        Ability::rule_change(&CHEAPER),
        Ability::rule_change(&ANY_TURN).in_paragraph_before(),
        Ability::foretell(),
    ])
    .casting(&[CastingOption::Foretell(mana("{2}{U}"))])
    .card();
