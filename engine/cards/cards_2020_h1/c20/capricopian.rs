// Generated from the card store by `just card header`: notes go below the end marker.
//! Capricopian {X}{G}
//! Creature — Goat Hydra, 0/0
//!
//! This creature enters with X +1/+1 counters on it.
//! {2}: Put a +1/+1 counter on this creature, then you may reselect which player this creature is
//! attacking. Only the player this creature is attacking may activate this ability and only during
//! the declare attackers step. (It can't attack its controller.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Capricopian
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::X,
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
