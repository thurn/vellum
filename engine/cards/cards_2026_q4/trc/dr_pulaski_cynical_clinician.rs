// Generated from the card store by `just card header`: notes go below the end marker.
//! Dr. Pulaski, Cynical Clinician {1}{W}
//! Legendary Creature — Human Doctor, 2/2
//!
//! Seek out — Whenever you draw your second card each turn, you gain 4 life.
// End of the generated card header.
// Phase draft 97c5c624c545: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrPulaskiCynicalClinician
    .abilities(&[
        Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
            .effect(&gain_life(you(), 4)),
    ])
    .flavor_words(&[FlavorWord::new(0, "Seek out")])
    .card();
