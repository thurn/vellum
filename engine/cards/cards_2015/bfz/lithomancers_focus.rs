// Generated from the card store by `just card header`: notes go below the end marker.
//! Lithomancer's Focus {W}
//! Instant
//!
//! Target creature gets +2/+2 until end of turn. Prevent all damage that would be dealt to that
//! creature this turn by colorless sources.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LithomancersFocus
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
            prevent_damage(
                Recipients::Permanents(target()),
                Prevention::AllFromAnySource,
                Some(&Filter::Colorless),
                PreventSide::To,
                false,
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
