// Generated from the card store by `just card header`: notes go below the end marker.
//! Ward Sliver {4}{W}
//! Creature — Sliver, 2/2
//!
//! As this creature enters, choose a color.
//! All Slivers have protection from the chosen color.
// End of the generated card header.
// Provisional (unread 0b8ec7ee1dff, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WardSliver
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::Subtype(Subtype::Sliver)),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::ChosenColor)],
        }),
    ])
    .card();
