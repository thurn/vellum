// Generated from the card store by `just card header`: notes go below the end marker.
//! Vedalken Plotter {2}{U}
//! Creature — Vedalken Wizard, 1/1
//!
//! When this creature enters, exchange control of target land you control and target land an
//! opponent controls.
// End of the generated card header.
// Provisional (unread bf8d63ddc08d, rulings, ui): `just set debt` says what is left to settle.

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
