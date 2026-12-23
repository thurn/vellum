// Generated from the card store by `just card header`: notes go below the end marker.
//! Bard the Bowman {1}{W}{U}
//! Legendary Creature — Human Archer, 1/3
//!
//! Reach
//! Whenever you draw your second card each turn, put a +1/+1 counter on target creature. It gains
//! lifelink until end of turn.
// End of the generated card header.
// Phase draft 49ada9799925: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BardTheBowman
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::LIFELINK)],
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .card();
