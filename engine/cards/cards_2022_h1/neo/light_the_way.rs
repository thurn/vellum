// Generated from the card store by `just card header`: notes go below the end marker.
//! Light the Way {W}
//! Instant
//!
//! Choose one —
//! • Put a +1/+1 counter on target creature or Vehicle. Untap it.
//! • Return target permanent you control to its owner's hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LightTheWay
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                Effect::Untap(target()),
            ]),
            &[TargetSpec::permanent(Filter::AnyOf(&[
                creature(),
                Filter::Subtype(Subtype::Vehicle),
            ]))],
        ),
        Mode::new(&return_to_hand(target()), &[TargetSpec::permanent(yours())]),
    ]))])
    .card();
