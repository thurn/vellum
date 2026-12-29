// Generated from the card store by `just card header`: notes go below the end marker.
//! Pipsqueak, Rebel Strongarm {2}{W}
//! Legendary Creature — Human Rebel Ally, 4/4
//!
//! Pipsqueak can't attack alone unless he has a +1/+1 counter on him.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PipsqueakRebelStrongarm
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Alone {
            attack: true,
            block: false,
            creatures: Objects::This,
        },
        when: When::AsUsual,
    })
    .only_if(&Condition::Not(&Condition::Is(
        this(),
        with_counter(CounterKind::PlusOne),
    )))])
    .card();
