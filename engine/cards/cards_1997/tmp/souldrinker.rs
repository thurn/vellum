// Generated from the card store by `just card header`: notes go below the end marker.
//! Souldrinker {3}{B}
//! Creature — Spirit, 2/2
//!
//! Pay 3 life: Put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft e038e4e6a465: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::Souldrinker
        .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Life(3)]))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
        .card();
