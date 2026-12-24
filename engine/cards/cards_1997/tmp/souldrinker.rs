// Generated from the card store by `just card header`: notes go below the end marker.
//! Souldrinker {3}{B}
//! Creature — Spirit, 2/2
//!
//! Pay 3 life: Put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread e038e4e6a465, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::Souldrinker
        .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Life(3)]))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
        .card();
