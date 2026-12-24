// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Spy {R}
//! Creature — Goblin Rogue, 1/1
//!
//! Play with the top card of your library revealed.
// End of the generated card header.
// Provisional (unread fc9df694ee3a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinSpy
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Player(PlayerRules::TOP_CARD_REVEALED),
        when: When::AsUsual,
    })])
    .card();
