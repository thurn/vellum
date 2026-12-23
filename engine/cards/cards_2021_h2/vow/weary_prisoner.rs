// Generated from the card store by `just card header`: notes go below the end marker.
//! Weary Prisoner {3}{R}
//! Creature — Human Werewolf, 2/6
//!
//! Defender
//! Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
//!
//! Wrathful Jailbreaker
//! Creature — Werewolf, 6/6
//!
//! This creature attacks each combat if able.
//! Nightbound (If a player casts at least two spells during their own turn, it becomes day next
//! turn.)
// End of the generated card header.
// Phase draft f44e2d87e838: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::WearyPrisoner,
    PrintedShape::WearyPrisoner,
    &[
        Printed::WearyPrisoner
            .keywords(Keywords::DEFENDER)
            .abilities(&[Ability::daybound()]),
        Printed::WrathfulJailbreaker.abilities(&[
            Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::MustAttack(Objects::This),
                when: When::AsUsual,
            }),
            Ability::nightbound(),
        ]),
    ],
);
