// Generated from the card store by `just card header`: notes go below the end marker.
//! Unspeakable Symbol {1}{B}{B}
//! Enchantment
//!
//! Pay 3 life: Put a +1/+1 counter on target creature.
// End of the generated card header.
// Provisional (unread b60447d90bb7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnspeakableSymbol
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Life(3)]))
        .target(&TargetSpec::creature())
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
