// Generated from the card store by `just card header`: notes go below the end marker.
//! Sisterhood of Karn {1}{G}
//! Creature — Cleric, 0/0
//!
//! This creature enters with a +1/+1 counter on it.
//! Paradox — Whenever you cast a spell from anywhere other than your hand, double the number of
//! +1/+1 counters on this creature.
// End of the generated card header.
// Provisional (unread 3e99c1a6c892, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SisterhoodOfKarn
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        )),
        Ability::triggered(&const { Trigger::casts_outside_hand(Players::You, Filter::Any) })
            .effect(&double_counters(this(), CounterKind::PlusOne)),
    ])
    .flavor_words(&[FlavorWord::new(1, "Paradox")])
    .card();
