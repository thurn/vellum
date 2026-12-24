// Generated from the card store by `just card header`: notes go below the end marker.
//! Sol Grail {3}
//! Artifact
//!
//! As this artifact enters, choose a color.
//! {T}: Add one mana of the chosen color.
// End of the generated card header.
// Provisional (unread adea729467c2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SolGrail
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
        Ability::mana_of(Cost::TAP, &[Term::chosen_color()]),
    ])
    .card();
