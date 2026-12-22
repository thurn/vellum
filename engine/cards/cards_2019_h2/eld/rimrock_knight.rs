// Generated from the card store by `just card header`: notes go below the end marker.
//! Rimrock Knight {1}{R}
//! Creature — Dwarf Knight, 3/1
//!
//! This creature can't block.
//!
//! Boulder Rush {R}
//! Instant — Adventure
//!
//! Target creature gets +2/+0 until end of turn. (Then exile this card. You may cast the creature
//! later from exile.)
// End of the generated card header.
// Phase draft 805f076d3422: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::RimrockKnight,
    PrintedShape::RimrockKnight,
    &[
        Printed::RimrockKnight.abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        })]),
        Printed::BoulderRush.abilities(&[Ability::spell().target(&TargetSpec::creature()).effect(
            &modify(
                target(),
                &[Modification::ModifyPt(2, 0)],
                Duration::EndOfTurn,
            ),
        )]),
    ],
);
