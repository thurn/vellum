// Generated from the card store by `just card header`: notes go below the end marker.
//! Gnarled Effigy {4}
//! Artifact
//!
//! {4}, {T}: Put a -1/-1 counter on target creature.
// End of the generated card header.
// Provisional (unread 4d55fea75797, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GnarledEffigy
    .abilities(
        &[Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::MinusOne, 1))],
    )
    .card();
