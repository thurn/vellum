// Generated from the card store by `just card header`: notes go below the end marker.
//! Manor Gate
//! Land — Gate
//!
//! This land enters tapped.
//! As this land enters, choose a color other than green.
//! {T}: Add {G} or one mana of the chosen color.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ManorGate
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
