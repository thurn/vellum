// Generated from the card store by `just card header`: notes go below the end marker.
//! Monk Gyatso {3}{W}
//! Legendary Creature — Human Monk, 3/3
//!
//! Whenever another creature you control becomes the target of a spell or ability, you may airbend
//! that creature. (Exile it. While it's exiled, its owner may cast it for {2} rather than its mana
//! cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::MonkGyatso
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::BecomesTarget,
        Subject::Another(Filter::All(&[creature(), yours()])),
    ))
    .effect(&may(you(), &airbend(Objects::TriggeredOn)))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
