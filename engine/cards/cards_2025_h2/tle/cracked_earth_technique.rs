// Generated from the card store by `just card header`: notes go below the end marker.
//! Cracked Earth Technique {4}{G}
//! Sorcery — Lesson
//!
//! Earthbend 3, then earthbend 3. You gain 3 life. (To earthbend 3, target land you control becomes
//! a 0/0 creature with haste that's still a land. Put three +1/+1 counters on it. When it dies or
//! is exiled, return it to the battlefield tapped.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrackedEarthTechnique
    .abilities(&[Ability::spell()
        .targeting(&[earthbend_target(), earthbend_target()])
        .effect(&sequence(&[
            earthbend(target(), Amount::Fixed(3)),
            earthbend(nth_target(1), Amount::Fixed(3)),
            gain_life(you(), 3),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
