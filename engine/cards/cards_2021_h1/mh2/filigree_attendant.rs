// Generated from the card store by `just card header`: notes go below the end marker.
//! Filigree Attendant {2}{U}{U}
//! Artifact Creature — Homunculus, */3
//!
//! Flying
//! Filigree Attendant's power is equal to the number of artifacts you control.
// End of the generated card header.
// Provisional (unread bdb87b61770b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FiligreeAttendant
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[power_is(&Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Whose(&Players::You),
        ]))))],
    })])
    .card();
