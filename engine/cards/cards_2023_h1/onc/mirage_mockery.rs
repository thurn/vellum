// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirage Mockery {2}{U}
//! Sorcery
//!
//! Choose one —
//! • Create a token that's a copy of target artifact creature you control.
//! • Create a token that's a copy of target nonartifact creature you control.
//! Entwine {2}{U} (Choose both if you pay the entwine cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MirageMockery
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &create_copy(you(), target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[creature(), Filter::Types(Types::ARTIFACT), yours()]),
            )],
        ),
        Mode::new(
            &create_copy(you(), target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    creature(),
                    Filter::Not(&Filter::Types(Types::ARTIFACT)),
                    yours(),
                ]),
            )],
        ),
    ]))])
    .casting(&[CastingOption::Entwine {
        cost: mana("{2}{U}"),
        parts: &[],
    }])
    .card();
