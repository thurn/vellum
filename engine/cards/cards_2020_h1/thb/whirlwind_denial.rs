// Generated from the card store by `just card header`: notes go below the end marker.
//! Whirlwind Denial {2}{U}
//! Instant
//!
//! For each spell and ability your opponents control, counter it unless its controller pays {4}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhirlwindDenial
    .abilities(&[Ability::spell().effect(&Effect::OnStack(
        StackEffect::CounterOpponentsUnlessPaid(mana("{4}")),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
