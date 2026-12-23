// Generated from the card store by `just card header`: notes go below the end marker.
//! Sandbenders' Storm {3}{W}
//! Instant
//!
//! Choose one —
//! • Destroy target creature with power 4 or greater.
//! • Earthbend 3. (Target land you control becomes a 0/0 creature with haste that's still a land.
//! Put three +1/+1 counters on it. When it dies or is exiled, return it to the battlefield tapped.)
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SandbendersStorm
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        spree: false,
        modes: &[
            Mode::new(
                &destroy(target()),
                &[TargetSpec::permanent(Filter::All(&[
                    creature(),
                    power_at_least(4),
                ]))],
            ),
            Mode::new(
                &earthbend(target(), Amount::Fixed(3)),
                &[earthbend_target()],
            ),
        ],
    })])
    .card();
