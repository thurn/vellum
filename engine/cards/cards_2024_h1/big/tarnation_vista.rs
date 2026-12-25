// Generated from the card store by `just card header`: notes go below the end marker.
//! Tarnation Vista
//! Land
//!
//! This land enters tapped. As it enters, choose a color.
//! {T}: Add one mana of the chosen color.
//! {1}, {T}: For each color among monocolored permanents you control, add one mana of that color.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TarnationVista
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)).in_paragraph_before(),
        Ability::mana_of(Cost::TAP, &[Term::chosen_color()]),
        Ability::mana_of(
            Cost::of(mana("{1}"), &[CostPart::TAP]),
            &Term::EACH_MONOCOLORED_COLOR,
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
