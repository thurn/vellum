// Generated from the card store by `just card header`: notes go below the end marker.
//! Mass Manipulation {X}{X}{U}{U}{U}{U}
//! Sorcery
//!
//! Gain control of X target creatures and/or planeswalkers.
// End of the generated card header.
// Provisional (unread 40a1cc9dc214, rulings, ui): `just set debt` says what is left to settle.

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
