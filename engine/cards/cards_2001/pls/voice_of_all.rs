// Generated from the card store by `just card header`: notes go below the end marker.
//! Voice of All {2}{W}{W}
//! Creature — Angel, 2/2
//!
//! Flying
//! As this creature enters, choose a color.
//! This creature has protection from the chosen color.
// End of the generated card header.
// Provisional (unread 739364fd1a50, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoiceOfAll
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::AddProtection(Protection::ChosenColor)],
        }),
    ])
    .card();
