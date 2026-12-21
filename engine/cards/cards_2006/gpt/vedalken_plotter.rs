// Generated from the card store by `just card header`: notes go below the end marker.
//! Vedalken Plotter {2}{U}
//! Creature — Vedalken Wizard, 1/1
//!
//! When this creature enters, exchange control of target land you control and target land an
//! opponent controls.
// End of the generated card header.
// Phase draft bf8d63ddc08d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VedalkenPlotter
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .targeting(&[
            TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ])),
            TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::EachOpponent),
            ])),
        ])
        .effect(&exchange_control(nth_target(0), nth_target(1)))])
    .card();
