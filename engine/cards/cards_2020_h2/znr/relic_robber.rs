// Generated from the card store by `just card header`: notes go below the end marker.
//! Relic Robber {2}{R}
//! Creature — Goblin Rogue, 2/2
//!
//! Haste
//! Whenever this creature deals combat damage to a player, that player creates a 0/1 colorless
//! Goblin Construct artifact creature token with "This token can't block" and "At the beginning of
//! your upkeep, this token deals 1 damage to you."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static NO_BLOCK: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::Block(Objects::This),
    when: When::Never,
};

// Token printings as made by: Relic Robber
static GOBLIN_CONSTRUCT: CardDef = Token::GoblinConstructToken
    .abilities(&[
        Ability::rule_change(&NO_BLOCK),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&deal_damage_to(you(), 1)),
    ])
    .card();

pub static CARD: CardDef = Printed::RelicRobber
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&create_tokens(
            that_player(),
            &GOBLIN_CONSTRUCT,
            1,
        )),
    ])
    .card()
    .creating(&[&GOBLIN_CONSTRUCT]);
