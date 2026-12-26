// Generated from the card store by `just card header`: notes go below the end marker.
//! Thrilling Discovery {R}{W}
//! Sorcery
//!
//! You gain 2 life. Then you may discard two cards. If you do, draw three cards.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThrillingDiscovery
    .abilities(&[Ability::spell().effect(&sequence(&[
        gain_life(you(), 2),
        may(you(), &discard(you(), 2)),
        if_then(Condition::Did, &draw(you(), 3)),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen, Join::Stop])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
