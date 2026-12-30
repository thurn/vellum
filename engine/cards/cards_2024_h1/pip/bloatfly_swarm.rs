// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloatfly Swarm {3}{B}
//! Creature — Insect Mutant, 0/0
//!
//! Flying
//! This creature enters with five +1/+1 counters on it.
//! If damage would be dealt to this creature while it has a +1/+1 counter on it, prevent that
//! damage, remove that many +1/+1 counters from it, then give each player a rad counter for each
//! +1/+1 counter removed this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloatflySwarm
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(5),
        )),
        Ability::replacing(&Replacement::prevents_damage_giving_each_player(
            CounterKind::PlusOne,
            CounterKind::Rad,
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
