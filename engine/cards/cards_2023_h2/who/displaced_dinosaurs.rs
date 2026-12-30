// Generated from the card store by `just card header`: notes go below the end marker.
//! Displaced Dinosaurs {5}{G}{G}
//! Creature — Dinosaur, 7/7
//!
//! As a historic permanent you control enters, it becomes a 7/7 Dinosaur creature in addition to
//! its other types. (Artifacts, legendaries, and Sagas are historic.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DisplacedDinosaurs
    .abilities(&[Ability::replacing(&Replacement::enter_modified(
        &Filter::All(&[Filter::Historic, yours()]),
        &[
            Modification::SetBasePt(&Amount::Fixed(7), &Amount::Fixed(7)),
            Modification::AddSubtype(Subtype::Dinosaur),
            Modification::AddTypes(Types::CREATURE),
        ],
    ))])
    .card();
