// Generated from the card store by `just card header`: notes go below the end marker.
//! Vault 75: Middle School {2}{W}{W}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Exile all creatures with power 4 or greater.
//! II, III — Put a +1/+1 counter on each creature you control.
// End of the generated card header.
// Provisional (unread 29c1f37e7a7b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Vault75MiddleSchool
    .abilities(&[
        Ability::chapter(1).effect(&exile(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            power_at_least(4),
        ])))),
        Ability::chapters::<2, 3>().effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
