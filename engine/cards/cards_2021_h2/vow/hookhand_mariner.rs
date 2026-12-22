// Generated from the card store by `just card header`: notes go below the end marker.
//! Hookhand Mariner {3}{G}
//! Creature — Human Werewolf, 4/4
//!
//! Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
//!
//! Riphook Raider
//! Creature — Werewolf, 6/4
//!
//! This creature can't be blocked by creatures with power 2 or less.
//! Nightbound (If a player casts at least two spells during their own turn, it becomes day next
//! turn.)
// End of the generated card header.
// Phase draft 9e80497ab8c7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::HookhandMariner,
    PrintedShape::HookhandMariner,
    &[
        Printed::HookhandMariner.abilities(&[Ability::daybound()]),
        Printed::RiphookRaider.abilities(&[
            Ability::rule_change(&blocked_by(
                Objects::This,
                BlockedBy::Matching(&power_at_most(2)),
            )),
            Ability::nightbound(),
        ]),
    ],
);
