// Generated from the card store by `just card header`: notes go below the end marker.
//! Knight of Dusk's Shadow {1}{B}
//! Creature — Human Knight, 2/2
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Your opponents can't gain life.
//! {1}{B}: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft c12e73e63b29: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KnightOfDusksShadow
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachOpponent,
            what: Governed::Player(PlayerRules::CANT_GAIN_LIFE),
            when: When::AsUsual,
        }),
        Ability::activated(Cost::mana(mana("{1}{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
