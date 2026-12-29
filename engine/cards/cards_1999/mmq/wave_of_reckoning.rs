// Generated from the card store by `just card header`: notes go below the end marker.
//! Wave of Reckoning {4}{W}
//! Sorcery
//!
//! Each creature deals damage to itself equal to its power.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WaveOfReckoning
    .abilities(&[Ability::spell()
        .recipient_first()
        .effect(&damage_to_themselves(permanents(creature())))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
