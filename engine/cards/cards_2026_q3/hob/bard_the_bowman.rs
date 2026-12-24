// Generated from the card store by `just card header`: notes go below the end marker.
//! Bard the Bowman {1}{W}{U}
//! Legendary Creature — Human Archer, 1/3
//!
//! Reach
//! Whenever you draw your second card each turn, put a +1/+1 counter on target creature. It gains
//! lifelink until end of turn.
// End of the generated card header.
// Provisional (unread 49ada9799925, rulings, ui): `just set debt` says what is left to settle.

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
