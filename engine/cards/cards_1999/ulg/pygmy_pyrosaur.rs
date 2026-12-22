// Generated from the card store by `just card header`: notes go below the end marker.
//! Pygmy Pyrosaur {1}{R}
//! Creature — Lizard, 1/1
//!
//! This creature can't block.
//! {R}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Phase draft 865114a3cab0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PygmyPyrosaur
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
