// Generated from the card store by `just card header`: notes go below the end marker.
//! Teyo, the Shieldmage {2}{W}
//! Legendary Planeswalker — Teyo, loyalty 5
//!
//! You have hexproof. (You can't be the target of spells or abilities your opponents control.)
//! −2: Create a 0/3 white Wall creature token with defender.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Teyo, the Shieldmage
static WALL: CardDef = Token::WallToken.keywords(Keywords::DEFENDER).card();

pub static CARD: CardDef = Printed::TeyoTheShieldmage
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::HEXPROOF),
            when: When::AsUsual,
        }),
        Ability::activated(Cost::loyalty(-2)).effect(&create_tokens(you(), &WALL, 1)),
    ])
    .card()
    .creating(&[&WALL]);
