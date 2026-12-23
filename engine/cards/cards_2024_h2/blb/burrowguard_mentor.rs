// Generated from the card store by `just card header`: notes go below the end marker.
//! Burrowguard Mentor {G}{W}
//! Creature — Rabbit Soldier, */*
//!
//! Trample
//! Burrowguard Mentor's power and toughness are each equal to the number of creatures you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURES_YOU_CONTROL: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::BurrowguardMentor
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(&CREATURES_YOU_CONTROL, &CREATURES_YOU_CONTROL)],
    })])
    .card();
