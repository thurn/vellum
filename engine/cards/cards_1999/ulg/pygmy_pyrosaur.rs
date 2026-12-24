// Generated from the card store by `just card header`: notes go below the end marker.
//! Pygmy Pyrosaur {1}{R}
//! Creature — Lizard, 1/1
//!
//! This creature can't block.
//! {R}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 865114a3cab0, rulings, ui): `just set debt` says what is left to settle.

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
