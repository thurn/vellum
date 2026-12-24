// Generated from the card store by `just card header`: notes go below the end marker.
//! Necrogen Censer {3}
//! Artifact
//!
//! This artifact enters with two charge counters on it.
//! {T}, Remove a charge counter from this artifact: Target player loses 2 life.
// End of the generated card header.
// Provisional (unread 639c21c74e5e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NecrogenCenser
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Charge,
            &Amount::Fixed(2),
        )),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::remove(CounterKind::Charge),
        ]))
        .target(&TargetSpec::player())
        .effect(&lose_life(target_player(), 2)),
    ])
    .card();
