// Generated from the card store by `just card header`: notes go below the end marker.
//! Battlefront Krushok {4}{G}
//! Creature — Beast, 3/4
//!
//! This creature can't be blocked by more than one creature.
//! Each creature you control with a +1/+1 counter on it can't be blocked by more than one creature.
// End of the generated card header.
// Provisional (unread 48aeab65dba3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BattlefrontKrushok
    .abilities(&[
        Ability::rule_change(&blocked_by(Objects::This, BlockedBy::AtMost(1))),
        Ability::rule_change(&blocked_by(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                with_counter(CounterKind::PlusOne),
            ])),
            BlockedBy::AtMost(1),
        )),
    ])
    .card();
