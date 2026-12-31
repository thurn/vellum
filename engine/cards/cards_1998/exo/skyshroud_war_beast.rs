// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyshroud War Beast {1}{G}
//! Creature — Beast, */*
//!
//! Trample
//! As this creature enters, choose an opponent.
//! Skyshroud War Beast's power and toughness are each equal to the number of nonbasic lands the
//! chosen player controls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CHOSEN_NONBASIC: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Not(&Filter::Supertypes(Supertypes::BASIC)),
    Filter::Whose(&Players::Chosen),
])));

pub static CARD: CardDef = Printed::SkyshroudWarBeast
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Opponent)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(&CHOSEN_NONBASIC, &CHOSEN_NONBASIC)],
        }),
    ])
    .card();
