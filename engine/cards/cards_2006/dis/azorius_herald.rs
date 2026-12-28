// Generated from the card store by `just card header`: notes go below the end marker.
//! Azorius Herald {2}{W}
//! Creature — Spirit, 2/1
//!
//! This creature can't be blocked.
//! When this creature enters, you gain 4 life.
//! When this creature enters, sacrifice it unless {U} was spent to cast it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AzoriusHerald
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        }),
        when_enters(&gain_life(you(), 4)),
        when_enters(&if_then(
            Condition::Not(&Condition::SpentMana(mana("{U}"))),
            &sacrifice(this()),
        )),
    ])
    .card();
