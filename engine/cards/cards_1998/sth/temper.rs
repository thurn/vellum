// Generated from the card store by `just card header`: notes go below the end marker.
//! Temper {X}{1}{W}
//! Instant
//!
//! Prevent the next X damage that would be dealt to target creature this turn. For each 1 damage
//! prevented this way, put a +1/+1 counter on that creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Temper
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&prevent_next_amount_then(&Amount::X, 1)),
        Ability::replacing(&Replacement::IF_PREVENTED)
            .effect(&counters_for_prevented(CounterKind::PlusOne)),
    ])
    .card();
