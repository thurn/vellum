// Generated from the card store by `just card header`: notes go below the end marker.
//! Stonewise Fortifier {1}{W}
//! Creature — Human Wizard, 2/2
//!
//! {4}{W}: Prevent all damage that would be dealt to this creature by target creature this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StonewiseFortifier
    .abilities(&[Ability::activated(Cost::mana(mana("{4}{W}")))
        .target(&TargetSpec::creature())
        .effect(&prevent_from_to(target(), this()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
