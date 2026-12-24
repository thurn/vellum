// Generated from the card store by `just card header`: notes go below the end marker.
//! Mass Manipulation {X}{X}{U}{U}{U}{U}
//! Sorcery
//!
//! Gain control of X target creatures and/or planeswalkers.
// End of the generated card header.
// Phase draft 40a1cc9dc214: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MassManipulation
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly_x(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::Control],
            Duration::Indefinite,
        ))])
    .card();
