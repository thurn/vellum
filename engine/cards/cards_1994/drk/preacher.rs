// Generated from the card store by `just card header`: notes go below the end marker.
//! Preacher {1}{W}{W}
//! Creature — Human Cleric, 1/1
//!
//! You may choose not to untap this creature during your untap step.
//! {T}: For as long as this creature remains tapped, gain control of target creature of an
//! opponent's choice they control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Preacher
    .abilities(&[
        Ability::rule_change(&MAY_STAY_TAPPED),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::creature_of_opponents_choice_they_control())
            .effect(&modify(
                target(),
                &[Modification::Control],
                Duration::WhileSource(SourceBound::TAPPED),
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
