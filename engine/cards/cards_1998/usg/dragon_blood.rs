// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragon Blood {3}
//! Artifact
//!
//! {3}, {T}: Put a +1/+1 counter on target creature.
// End of the generated card header.
// Provisional (unread c2b75e6bcaf4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragonBlood
    .abilities(
        &[Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1))],
    )
    .card();
