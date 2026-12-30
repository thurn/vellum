// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodspore Thrinax {2}{G}{G}
//! Creature — Lizard, 2/2
//!
//! Devour 1 (As this creature enters, you may sacrifice any number of creatures. It enters with
//! that many +1/+1 counters on it.)
//! Each other creature you control enters with an additional X +1/+1 counters on it, where X is the
//! number of +1/+1 counters on this creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodsporeThrinax
    .abilities(&[
        Ability::devour(1),
        Ability::replacing(&Replacement::others_enter_with_counters(
            &Filter::All(&[creature(), yours()]),
            CounterKind::PlusOne,
            &Amount::Counters(Objects::This, CounterKind::PlusOne),
        )),
    ])
    .card();
