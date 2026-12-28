// Generated from the card store by `just card header`: notes go below the end marker.
//! Thriving Isle
//! Land
//!
//! This land enters tapped. As it enters, choose a color other than blue.
//! {T}: Add {U} or one mana of the chosen color.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThrivingIsle
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::replacing(&Replacement::choose_color_as_enters_other_than(
            ManaColor::Blue,
        ))
        .in_paragraph_before(),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        Ability::mana_of(Cost::TAP, &[Term::chosen_color()]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
