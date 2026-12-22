// Generated from the card store by `just card header`: notes go below the end marker.
//! Fallen Askari {1}{B}
//! Creature — Human Knight, 2/2
//!
//! Flanking (Whenever a creature without flanking blocks this creature, the blocking creature gets
//! -1/-1 until end of turn.)
//! This creature can't block.
// End of the generated card header.
// Phase draft e07002c3618c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FallenAskari
    .keywords(Keywords::FLANKING)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::flanking(),
    ])
    .card();
