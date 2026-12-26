// Generated from the card store by `just card header`: notes go below the end marker.
//! Swallow Whole {W}
//! Sorcery
//!
//! As an additional cost to cast this spell, tap an untapped creature you control.
//! Exile target tapped creature. Put a +1/+1 counter on the creature tapped to pay this spell's
//! additional cost.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SwallowWhole
    .additional_cost(&[CostPart::tap_n(creature(), 1)])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Tapped,
        ])))
        .effect(&sequence(&[
            exile(target()),
            add_counters(Objects::Paid(CostAction::Tap), CounterKind::PlusOne, 1),
        ]))])
    .card();
