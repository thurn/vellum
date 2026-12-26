// Generated from the card store by `just card header`: notes go below the end marker.
//! Settle Beyond Reality {4}{W}
//! Sorcery
//!
//! Choose one or both —
//! • Exile target creature you don't control.
//! • Exile target creature you control, then return it to the battlefield under its owner's
//! control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SettleBeyondReality
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::range(1, 2),
        &[
            Mode::new(
                &exile(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::Whose(&Players::You)),
                    ]),
                )],
            ),
            Mode::new(
                &sequence(&[
                    exile(target()),
                    put_onto_battlefield(&onto_battlefield(those())),
                ]),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )],
            ),
        ],
    ))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then])
        .refers(&[(0, Reference::It)])])
    .card();
