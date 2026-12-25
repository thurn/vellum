// Generated from the card store by `just card header`: notes go below the end marker.
//! Branching Evolution {2}{G}
//! Enchantment
//!
//! If one or more +1/+1 counters would be put on a creature you control, twice that many +1/+1
//! counters are put on that creature instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BranchingEvolution
    .abilities(&[Ability::replacing(&Replacement::counters_put(
        &creature_you_control(),
        Some(CounterKind::PlusOne),
        false,
        Rewrite::Multiply(2),
    ))])
    .card();
