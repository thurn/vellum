// Generated from the card store by `just card header`: notes go below the end marker.
//! Energy Arc {W}{U}
//! Instant
//!
//! Untap any number of target creatures. Prevent all combat damage that would be dealt to and dealt
//! by those creatures this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnergyArc
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature().range(0, u8::MAX))
        .effect(&sequence(&[
            Effect::Untap(target()),
            prevent_all_combat_damage(target(), PreventSide::ToAndBy),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
