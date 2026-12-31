// Generated from the card store by `just card header`: notes go below the end marker.
//! Thriving Grove
//! Land
//!
//! This land enters tapped. As it enters, choose a color other than green.
//! {T}: Add {G} or one mana of the chosen color.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThrivingGrove
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::replacing(&Replacement::choose_color_as_enters_other_than(
            ManaColor::Green,
        ))
        .in_paragraph_before(),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::mana_of(Cost::TAP, &[Term::chosen_color()]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LAND: &str = Card::ThrivingGrove;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("The land enters tapped after its controller chooses red")
                .hand(P0, &[LAND])
                .actions(&[
                    ME.plays(LAND),
                    ME.chooses_color(Colors::RED),
                    ME.tapped(LAND, 1),
                ]),
        ];
}
