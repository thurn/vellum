// Generated from the card store by `just card header`: notes go below the end marker.
//! Shambling Remains {1}{B}{R}
//! Creature — Zombie Horror, 4/3
//!
//! This creature can't block.
//! Unearth {B}{R} ({B}{R}: Return this card from your graveyard to the battlefield. It gains haste.
//! Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth
//! only as a sorcery.)
// End of the generated card header.
// Phase draft 176f7f8a9abe: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShamblingRemains
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::unearth(mana("{B}{R}"), 2),
        Ability::unearth_exile(),
    ])
    .card();
