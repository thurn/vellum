// Generated from the card store by `just card header`: notes go below the end marker.
//! Phantom Wurm {4}{G}{G}
//! Creature — Wurm Spirit, 2/0
//!
//! This creature enters with four +1/+1 counters on it.
//! If damage would be dealt to this creature, prevent that damage. Remove a +1/+1 counter from this
//! creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhantomWurm
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(4),
        )),
        Ability::replacing(&Replacement::prevents_damage_always_remove_one_counter(
            CounterKind::PlusOne,
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
