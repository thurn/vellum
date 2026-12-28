// Generated from the card store by `just card header`: notes go below the end marker.
//! Simic Basilisk {4}{G}{G}
//! Creature — Basilisk Mutant, 0/0
//!
//! Graft 3 (This creature enters with three +1/+1 counters on it. Whenever another creature enters,
//! you may move a +1/+1 counter from this creature onto it.)
//! {1}{G}: Until end of turn, target creature with a +1/+1 counter on it gains "Whenever this
//! creature deals combat damage to a creature, destroy that creature at end of combat."
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SimicBasilisk
    .abilities(&[Ability::graft(3), Ability::graft_move()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
