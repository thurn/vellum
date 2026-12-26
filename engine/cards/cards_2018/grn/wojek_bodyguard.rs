// Generated from the card store by `just card header`: notes go below the end marker.
//! Wojek Bodyguard {2}{R}
//! Creature — Human Soldier, 3/3
//!
//! Mentor (Whenever this creature attacks, put a +1/+1 counter on target attacking creature with
//! lesser power.)
//! This creature can't attack or block alone.
// End of the generated card header.
// Provisional (unread fa459d83cb16, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WojekBodyguard
    .abilities(&[
        Ability::mentor(),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Alone {
                attack: true,
                block: true,
                creatures: Objects::This,
            },
            when: When::AsUsual,
        }),
    ])
    .card();
