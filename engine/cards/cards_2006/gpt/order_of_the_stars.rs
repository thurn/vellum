// Generated from the card store by `just card header`: notes go below the end marker.
//! Order of the Stars {W}
//! Creature — Human Cleric, 0/1
//!
//! Defender (This creature can't attack.)
//! As this creature enters, choose a color.
//! This creature has protection from the chosen color.
// End of the generated card header.
// Provisional (unread 1651514fc15d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrderOfTheStars
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::AddProtection(Protection::ChosenColor)],
        }),
    ])
    .card();
