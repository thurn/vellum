// Generated from the card store by `just card header`: notes go below the end marker.
//! Spirit of the Labyrinth {1}{W}
//! Enchantment Creature — Spirit, 3/1
//!
//! Each player can't draw more than one card each turn.
// End of the generated card header.
// Provisional (unread bfbe513cae9e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiritOfTheLabyrinth
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::Player(PlayerRules::ONE_DRAW_EACH_TURN),
        when: When::AsUsual,
    })])
    .card();
