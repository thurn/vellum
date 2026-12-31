// Generated from the card store by `just card header`: notes go below the end marker.
//! Thriving Moor
//! Land
//!
//! This land enters tapped. As it enters, choose a color other than black.
//! {T}: Add {B} or one mana of the chosen color.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThrivingMoor
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::replacing(&Replacement::choose_color_as_enters_other_than(
            ManaColor::Black,
        ))
        .in_paragraph_before(),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::mana_of(Cost::TAP, &[Term::chosen_color()]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LAND: &str = Card::ThrivingMoor;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("The land enters tapped after its controller chooses green")
                .hand(P0, &[LAND])
                .actions(&[
                    ME.plays(LAND),
                    ME.chooses_color(Colors::GREEN),
                    ME.tapped(LAND, 1),
                ]),
        ];
}
