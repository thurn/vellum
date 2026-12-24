// Generated from the card store by `just card header`: notes go below the end marker.
//! Kuldotha Ringleader {4}{R}
//! Creature — Giant Berserker, 4/4
//!
//! Battle cry (Whenever this creature attacks, each other attacking creature gets +1/+0 until end
//! of turn.)
//! This creature attacks each combat if able.
// End of the generated card header.
// Provisional (unread 0337d2332a30, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KuldothaRingleader
    .abilities(&[
        Ability::battle_cry(),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::This),
            when: When::AsUsual,
        }),
    ])
    .card();
